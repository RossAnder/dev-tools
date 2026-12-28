//! A flow's first stores, written by `plan open`: `context.toml`, `tasks.toml`
//! and the active-flow registry entry, in one idempotent call.
//!
//! Re-running on an existing slug leaves `context.toml` as it is, preserving
//! `created`, and leaves a present `tasks.toml` as it is apart from repairing a
//! missing sidecar. The registry entry is upserted either way. `created` names
//! the stores a run actually materialised.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use anyhow::Result;
use regex::Regex;
use toml::Value as TomlValue;

use crate::cli::{WriteIntegrityArgs, write_integrity_opts};
use crate::errors::{ErrorKind, tagged_err};
use crate::flow::active::{
    active_flow_path, build_entry as build_active_entry, drop_slug_rows, mutate_active,
    stored_worktree, upsert_entry,
};
use crate::flow::schema::STATUS_DRAFT;
use crate::integrity::refresh_sidecar;
use crate::io::{
    guard_write_path, read_toml, recheck_claude_containment, record_plan_path, relativise,
    repo_or_cwd_root, resolve_plan_arg, sidecar_covers_file, with_exclusive_lock,
    write_toml_with_sidecar,
};
use crate::layout::{CONTEXT_FILE, TASKS_FILE, check_store_path, flow_dir};
use crate::time::{now_rfc3339, today_toml_date};

/// Slug-shape regex: lowercase alphanumeric (digit allowed at start), with
/// optional `-` separators, total length 1..=64.
fn slug_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^[a-z0-9][a-z0-9-]{0,63}$").expect("slug regex compiles"))
}

/// Validate a slug against the canonical regex. Returns a `kind=validation`
/// tagged error on rejection so downstream JSON callers can branch on the
/// kind without regexing prose. Every path built from a slug goes through
/// this one validator, which is what keeps a slug from traversing.
pub(crate) fn validate_slug(slug: &str) -> Result<()> {
    if slug_regex().is_match(slug) {
        return Ok(());
    }
    Err(tagged_err(
        ErrorKind::Validation,
        None,
        format!("invalid slug: {slug} (must match ^[a-z0-9][a-z0-9-]{{0,63}}$)"),
    ))
}

fn flow_file(root: &Path, slug: &str, name: &str) -> PathBuf {
    flow_dir(root, slug).join(name)
}

/// The seed `context.toml`. `branch` is omitted when `None`, never written as
/// an empty string; `scope` is always present, `[]` when empty.
fn build_seed_doc(
    slug: &str,
    plan_path: &str,
    branch: Option<&str>,
    scope: &[String],
    today: toml::value::Datetime,
) -> TomlValue {
    let mut root = toml::map::Map::new();
    root.insert("slug".to_string(), TomlValue::String(slug.to_string()));
    root.insert(
        "plan_path".to_string(),
        TomlValue::String(plan_path.to_string()),
    );
    root.insert(
        "status".to_string(),
        TomlValue::String(STATUS_DRAFT.to_string()),
    );
    root.insert("created".to_string(), TomlValue::Datetime(today));
    root.insert("updated".to_string(), TomlValue::Datetime(today));
    if let Some(b) = branch {
        root.insert("branch".to_string(), TomlValue::String(b.to_string()));
    }
    let scope_arr: Vec<TomlValue> = scope.iter().map(|s| TomlValue::String(s.clone())).collect();
    root.insert("scope".to_string(), TomlValue::Array(scope_arr));
    TomlValue::Table(root)
}

/// The plan document as `context.toml` records it, resolved and checked as
/// every recorded `plan_path` is.
fn recorded_plan_path(root: &Path, plan: &Path) -> Result<String> {
    record_plan_path(root, &resolve_plan_arg(root, plan)).map_err(|_| {
        tagged_err(
            ErrorKind::Validation,
            None,
            format!(
                "the plan must be a `.md` document under the repo root, got `{}`",
                plan.display()
            ),
        )
    })
}

/// Materialise `seed` at `file` if missing, plus its sidecar. Idempotent: an
/// existing file keeps its bytes and only gains a missing sidecar.
///
/// `Ok(true)` means this call wrote the file; a sidecar-only repair reports
/// `false`, so the store, not the derived `.sha256`, is what a caller sees as
/// newly materialised.
fn bootstrap_seeded_store(
    file: &Path,
    seed: &TomlValue,
    integrity_args: &WriteIntegrityArgs,
) -> Result<bool> {
    let allow_outside = integrity_args.allow_outside;
    let write_sidecar = !integrity_args.no_write_integrity;
    let opts = write_integrity_opts(integrity_args);

    check_store_path(file)?;
    with_exclusive_lock(file, || {
        guard_write_path(file, allow_outside)?;
        if !allow_outside {
            recheck_claude_containment(file)?;
        }
        if !file.exists() {
            write_toml_with_sidecar(file, seed, opts)?;
            return Ok(true);
        }
        if write_sidecar && !sidecar_covers_file(file) {
            refresh_sidecar(file)?;
        }
        Ok(false)
    })
}

/// Bootstrap a store whose skeleton `io::seed_doc_for` keys by basename;
/// `Ok(true)` when this call wrote it.
fn bootstrap_store(file: &Path, integrity_args: &WriteIntegrityArgs) -> Result<bool> {
    bootstrap_seeded_store(file, &crate::io::seed_doc_for(file)?, integrity_args)
}

/// Bootstrap a flow's `plan.toml` if missing; `Ok(true)` when this call wrote it.
pub(crate) fn bootstrap_plan_store(
    file: &Path,
    integrity_args: &WriteIntegrityArgs,
) -> Result<bool> {
    bootstrap_store(file, integrity_args)
}

/// Drop `slug` from the active-flow registry. Absent entries are not an error.
pub(crate) fn deregister(slug: &str, integrity_args: &WriteIntegrityArgs) -> Result<()> {
    let file = active_flow_path(&repo_or_cwd_root()?);
    mutate_active(&file, integrity_args, |doc| {
        if let Some(rows) = doc.get_mut("active").and_then(TomlValue::as_array_mut) {
            drop_slug_rows(rows, slug);
        }
        Ok(())
    })
}

/// What one [`init_flow`] call materialised.
pub(crate) struct InitOutcome {
    /// Repo-relative, forward-slashed, in the order this run wrote them.
    pub(crate) created: Vec<String>,
}

/// Seed the flow's `context.toml` and `tasks.toml` where absent and upsert its
/// registry entry.
pub(crate) fn init_flow(
    slug: String,
    plan: PathBuf,
    branch: Option<String>,
    worktree: Option<PathBuf>,
    scope: Vec<String>,
    integrity: WriteIntegrityArgs,
) -> Result<InitOutcome> {
    validate_slug(&slug)?;
    let root = repo_or_cwd_root()?;
    let context_path = flow_file(&root, &slug, CONTEXT_FILE);
    check_store_path(&context_path)?;
    let plan_path = recorded_plan_path(&root, &plan)?;
    let tasks_path = flow_file(&root, &slug, TASKS_FILE);
    let mut created: Vec<String> = Vec::new();

    if context_path.exists() {
        // A hand-edited file that lost `created` cannot be re-seeded without
        // rewriting the immutable field, so it is refused.
        let doc = read_toml(&context_path)?;
        if doc.as_table().and_then(|t| t.get("created")).is_none() {
            return Err(tagged_err(
                ErrorKind::Validation,
                Some(context_path.clone()),
                format!(
                    "context.toml at {} is missing the immutable `created` field; refusing to re-init (hand-edit the file or remove it to re-bootstrap)",
                    context_path.display()
                ),
            ));
        }
    } else {
        let seed = build_seed_doc(
            &slug,
            &plan_path,
            branch.as_deref(),
            &scope,
            today_toml_date()?,
        );
        if bootstrap_seeded_store(&context_path, &seed, &integrity)? {
            created.push(relativise(&root, &context_path));
        }
    }

    if bootstrap_store(&tasks_path, &integrity)? {
        created.push(relativise(&root, &tasks_path));
    }

    let stored = worktree.as_deref().map(|w| stored_worktree(&root, w));
    let entry = build_active_entry(
        &slug,
        &now_rfc3339(),
        branch.as_deref(),
        stored.as_deref(),
        &scope,
    );
    upsert_entry(&slug, entry, &integrity)?;

    Ok(InitOutcome { created })
}
