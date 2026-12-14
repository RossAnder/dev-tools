//! `tomlctl flow doctor [--slug <s>] [--fix] [--json] [--dry-run]` —
//! invariant checks across the flow registry, with optional auto-repair
//! via `--fix`.
//!
//! ## Checks (run per flow, then once globally)
//!
//! Per-flow (each scoped to `<slug>`):
//! - `context.toml` exists at `<root>/.claude/flows/<slug>/context.toml`,
//!   and parses.
//! - The sidecars (`<file>.sha256`, for `context.toml` and `tasks.toml`) exist
//!   and their digests match a fresh recompute of the file's bytes. So does
//!   `plan.toml`'s, whose `plan-sidecar` check appears only for a flow
//!   holding that file.
//!
//! Global (run once):
//! - `active-flow.toml` registry entries point at flow dirs that exist on
//!   disk. Stale entries (pointing at a deleted flow) are reported; the
//!   `--fix` path prunes them, and rewrites each surviving absolute
//!   `binding.worktree` that resolves under the main worktree to its relative
//!   spelling. A value from another machine is left as it is.
//! - `.gitignore` does NOT have a top-level entry that masks `.claude/`.
//!   This is a warning (not a check failure) because gitignored `.claude/`
//!   has historically caused silent flow-state loss when an agent hooks
//!   pull a fresh worktree.
//!
//! ## Output shape
//!
//! ```json
//! {
//!   "ok": true,
//!   "checks": [
//!     {"name":"context-exists","scope":"<slug>","ok":true},
//!     {"name":"context-parses","scope":"<slug>","ok":true},
//!     {"name":"context-sidecar","scope":"<slug>","ok":true},
//!     {"name":"tasks-sidecar","scope":"<slug>","ok":true},
//!     {"name":"active-flow-registry","scope":"global","ok":true},
//!     {"name":"gitignore-claude","scope":"global","ok":true}
//!   ],
//!   "fixes_applied": [],
//!   "warnings": []
//! }
//! ```
//!
//! `--fix` is the only write path; it honours `WriteIntegrityArgs` +
//! `--dry-run`. It never creates a missing store and never rewrites a
//! flow's `context.toml`.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde_json::{Value as JsonValue, json};
use toml::Value as TomlValue;

use crate::cli::{WriteIntegrityArgs, write_integrity_opts};
use crate::errors::{ErrorKind, tagged_err};
use crate::flow::active::{
    active_flow_path, is_machine_local_worktree, mutate_active, normalise_entry_worktree,
    normalised_worktree, registry_anchor,
};
use crate::flow::schema::ActiveDoc;
use crate::integrity::{
    crlf_mismatch_clause, refresh_sidecar, refuse_crlf_stamp, sha256_hex_of_file, sidecar_path,
};
use crate::io::{
    guard_write_path, read_dir_sorted, read_toml, read_toml_with_source,
    recheck_claude_containment, relativise, repo_or_cwd_root, with_exclusive_lock,
    with_shared_lock, write_doc_unless_unchanged,
};
use crate::output::{print_json_compact, print_json_line};

/// Outcome of a sidecar-state probe. `Mismatch` carries the expected and
/// actual hex digests so the caller can format a directed failure detail
/// matching the CLAUDE.md contract.
enum SidecarStatus {
    Ok,
    Mismatch { expected: String, actual: String },
    Malformed,
}

/// Test whether the `<file>.sha256` sidecar carries a 64-hex digest equal
/// to a fresh recompute of `file`'s on-disk bytes. Returns:
/// - `None` when the sidecar is missing.
/// - `Some(SidecarStatus::Malformed)` when the sidecar is unreadable or
///   doesn't contain a 64-hex-char digest as its first whitespace token.
/// - `Some(SidecarStatus::Mismatch { expected, actual })` when present and
///   parseable, but the digest disagrees with the file's current bytes.
/// - `Some(SidecarStatus::Ok)` when present-and-matching.
///
/// The first probe takes no lock. A failing one is re-run once under the
/// shared lock, which a writer's exclusive sidecar-then-TOML rename excludes,
/// so a write in flight is not reported as a mismatch; if the lock cannot be
/// taken the unlocked result stands.
fn sidecar_state(file: &Path) -> Result<Option<SidecarStatus>> {
    let first = sidecar_state_unlocked(file)?;
    if !matches!(
        first,
        Some(SidecarStatus::Mismatch { .. } | SidecarStatus::Malformed)
    ) {
        return Ok(first);
    }
    let mut locked = None;
    let _ = with_shared_lock(file, || {
        locked = Some(sidecar_state_unlocked(file));
        Ok(())
    });
    locked.unwrap_or(Ok(first))
}

fn sidecar_state_unlocked(file: &Path) -> Result<Option<SidecarStatus>> {
    let sidecar = sidecar_path(file);
    if !sidecar.exists() {
        return Ok(None);
    }
    let raw = match fs::read_to_string(&sidecar) {
        Ok(s) => s,
        Err(_) => return Ok(Some(SidecarStatus::Malformed)),
    };
    let Some(expected) = raw.split_whitespace().next() else {
        return Ok(Some(SidecarStatus::Malformed));
    };
    if expected.len() != 64 || !expected.chars().all(|c| c.is_ascii_hexdigit()) {
        return Ok(Some(SidecarStatus::Malformed));
    }
    let actual = sha256_hex_of_file(file)?;
    if expected.eq_ignore_ascii_case(&actual) {
        Ok(Some(SidecarStatus::Ok))
    } else {
        Ok(Some(SidecarStatus::Mismatch {
            expected: expected.to_string(),
            actual,
        }))
    }
}

/// One check entry — accumulates into the `checks` array. `detail` is only
/// surfaced when the check is failing (the success path stays terse).
struct Check {
    name: &'static str,
    scope: String,
    ok: bool,
    detail: Option<String>,
}

impl Check {
    fn ok(name: &'static str, scope: impl Into<String>) -> Self {
        Self {
            name,
            scope: scope.into(),
            ok: true,
            detail: None,
        }
    }
    fn fail(name: &'static str, scope: impl Into<String>, detail: impl Into<String>) -> Self {
        Self {
            name,
            scope: scope.into(),
            ok: false,
            detail: Some(detail.into()),
        }
    }
    fn to_json(&self) -> JsonValue {
        let mut obj = serde_json::Map::new();
        obj.insert("name".to_string(), JsonValue::String(self.name.to_string()));
        obj.insert("scope".to_string(), JsonValue::String(self.scope.clone()));
        obj.insert("ok".to_string(), JsonValue::Bool(self.ok));
        // Always emit the `detail` key (null when absent) so orchestrators
        // iterating checks can read `.detail` uniformly without panicking on
        // key absence.
        obj.insert(
            "detail".to_string(),
            self.detail
                .as_ref()
                .map(|d| JsonValue::String(d.clone()))
                .unwrap_or(JsonValue::Null),
        );
        JsonValue::Object(obj)
    }
}

/// One fix entry — accumulates into the `fixes_applied` array. Under
/// `--dry-run` the fixes are surfaced with `ok=true` but no FS mutation.
struct Fix {
    name: &'static str,
    scope: String,
    action: String,
    ok: bool,
}

impl Fix {
    fn to_json(&self) -> JsonValue {
        json!({
            "name": self.name,
            "scope": self.scope,
            "action": self.action,
            "ok": self.ok,
        })
    }
}

/// Slug filter — the per-flow checks accept either a single explicit slug
/// or every slug under `.claude/flows/`. Returns the list of slug strings
/// (sorted, for deterministic output).
fn discover_slugs(flows_dir: &Path, slug: Option<&str>) -> Result<Vec<String>> {
    if let Some(s) = slug {
        return Ok(vec![s.to_string()]);
    }
    if !flows_dir.exists() {
        return Ok(Vec::new());
    }
    let entries = read_dir_sorted(flows_dir)?;
    let mut out = Vec::new();
    for e in entries {
        if !e.path().is_dir() {
            continue;
        }
        if let Some(name) = e.file_name().to_str() {
            out.push(name.to_string());
        }
    }
    Ok(out)
}

/// Emit the `name` sidecar check for `file`, recording a `(file, scope)`
/// pair on `stale_sidecars` for every non-ok outcome so `--fix` can
/// regenerate it. An absent artifact yields a trivially-passing check
/// carrying the skip reason — structurally present, semantically
/// not-applicable — which keeps the per-flow check count stable.
fn push_sidecar_check(
    root: &Path,
    slug: &str,
    name: &'static str,
    file: &Path,
    checks: &mut Vec<Check>,
    stale_sidecars: &mut Vec<(PathBuf, String)>,
) -> Result<()> {
    if !file.exists() {
        let filename = file
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        checks.push(Check {
            name,
            scope: slug.to_string(),
            ok: true,
            detail: Some(format!("skipped: {filename} does not exist")),
        });
        return Ok(());
    }
    match sidecar_state(file)? {
        Some(SidecarStatus::Ok) => checks.push(Check::ok(name, slug.to_string())),
        Some(SidecarStatus::Mismatch { expected, actual }) => {
            checks.push(Check::fail(
                name,
                slug.to_string(),
                format!(
                    "sidecar digest mismatch for {}: expected {}, actual {}{}",
                    relativise(root, file),
                    expected,
                    actual,
                    crlf_mismatch_clause(file, &expected)
                ),
            ));
            stale_sidecars.push((file.to_path_buf(), slug.to_string()));
        }
        Some(SidecarStatus::Malformed) => {
            checks.push(Check::fail(
                name,
                slug.to_string(),
                format!("sidecar digest mismatch for {}", relativise(root, file)),
            ));
            stale_sidecars.push((file.to_path_buf(), slug.to_string()));
        }
        None => {
            checks.push(Check::fail(
                name,
                slug.to_string(),
                format!("sidecar missing for {}", relativise(root, file)),
            ));
            stale_sidecars.push((file.to_path_buf(), slug.to_string()));
        }
    }
    Ok(())
}

/// Run all per-flow checks for a single slug, appending to `checks`. Returns
/// the `(file, scope)` pairs whose sidecars are stale (mismatched or
/// missing), which `--fix` regenerates.
fn check_one_flow(
    root: &Path,
    slug: &str,
    checks: &mut Vec<Check>,
) -> Result<Vec<(PathBuf, String)>> {
    let flow_dir = root.join(".claude").join("flows").join(slug);
    let context_file = flow_dir.join("context.toml");
    let tasks_file = flow_dir.join("tasks.toml");
    let plan_file = flow_dir.join("plan.toml");
    let mut stale_sidecars: Vec<(PathBuf, String)> = Vec::new();

    if context_file.exists() {
        checks.push(Check::ok("context-exists", slug.to_string()));
        match read_toml(&context_file) {
            Ok(_) => checks.push(Check::ok("context-parses", slug.to_string())),
            Err(e) => checks.push(Check::fail(
                "context-parses",
                slug.to_string(),
                format!("parsing context.toml: {e}"),
            )),
        }
    } else {
        checks.push(Check::fail(
            "context-exists",
            slug.to_string(),
            format!("missing: {}", relativise(root, &context_file)),
        ));
    }

    push_sidecar_check(
        root,
        slug,
        "context-sidecar",
        &context_file,
        checks,
        &mut stale_sidecars,
    )?;
    push_sidecar_check(
        root,
        slug,
        "tasks-sidecar",
        &tasks_file,
        checks,
        &mut stale_sidecars,
    )?;
    if plan_file.exists() {
        push_sidecar_check(
            root,
            slug,
            "plan-sidecar",
            &plan_file,
            checks,
            &mut stale_sidecars,
        )?;
    }

    Ok(stale_sidecars)
}

/// Inspect `active-flow.toml` for entries pointing at flow dirs that don't
/// exist on disk. Returns the list of stale slugs in registry order.
/// Missing registry → empty list (no entries → no stale entries).
fn collect_stale_active_slugs(root: &Path) -> Result<Vec<String>> {
    let registry = active_flow_path(root);
    if !registry.exists() {
        return Ok(Vec::new());
    }
    let s = match fs::read_to_string(&registry) {
        Ok(s) => s,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => {
            return Err(anyhow::Error::new(e))
                .with_context(|| format!("reading {}", registry.display()));
        }
    };
    let doc: TomlValue = match toml::from_str(&s) {
        Ok(d) => d,
        // Malformed registry: surface zero stale entries — `flow active list`
        // is the proper surface for parse warnings, doctor's auto-prune
        // intentionally only acts on slug→missing-dir entries it can
        // confidently identify.
        Err(_) => return Ok(Vec::new()),
    };
    let arr = match doc.get("active").and_then(|v| v.as_array()) {
        Some(a) => a,
        None => return Ok(Vec::new()),
    };
    let mut stale = Vec::new();
    for entry in arr {
        let Some(slug) = entry
            .as_table()
            .and_then(|t| t.get("slug"))
            .and_then(|v| v.as_str())
        else {
            continue;
        };
        let flow_dir = root.join(".claude").join("flows").join(slug);
        if !flow_dir.exists() {
            stale.push(slug.to_string());
        }
    }
    Ok(stale)
}

/// Detect a top-level `.claude/` (or `.claude`) entry in `.gitignore` —
/// surface as a `warnings[]` entry. Substring-line match per the task spec
/// ("simple line match — do NOT pull in a gitignore parser dep").
///
/// Returns `Some(<line>)` on hit, `None` on no `.gitignore`, or `None` if
/// no matching line was found.
fn detect_gitignored_claude(root: &Path) -> Option<String> {
    let gitignore = root.join(".gitignore");
    let s = fs::read_to_string(&gitignore).ok()?;
    for raw_line in s.lines() {
        let line = raw_line.trim();
        // Skip comments + blanks.
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        // Match `.claude` or `.claude/` patterns, optionally anchored
        // with leading `/` (top-level anchor in gitignore syntax). We
        // intentionally avoid a full gitignore parser per the plan's
        // "substring match is fine" note.
        let core = line.trim_start_matches('/').trim_end_matches('/');
        if core == ".claude" {
            return Some(raw_line.to_string());
        }
    }
    None
}

/// Apply a set of sidecar-regen fixes to disk. Each entry is a
/// `(file, scope)` pair where `file` is the artifact whose sidecar must be
/// refreshed. Acquires the standard exclusive lock + in-lock containment
/// guard before refreshing. Returns one `Fix` entry per attempt.
fn apply_sidecar_fixes(
    root: &Path,
    stale: &[(PathBuf, String)],
    integrity_args: &WriteIntegrityArgs,
    fixes: &mut Vec<Fix>,
) -> Result<()> {
    let allow_outside = integrity_args.allow_outside;
    for (file, scope) in stale {
        let result = with_exclusive_lock(file, || {
            // Re-run the in-lock guard so a leaf-symlink swap
            // between path-resolution and persist still fails closed.
            guard_write_path(file, allow_outside)?;
            if !allow_outside {
                recheck_claude_containment(file)?;
            }
            refresh_sidecar(file)?;
            Ok::<_, anyhow::Error>(())
        });
        match result {
            Ok(()) => fixes.push(Fix {
                name: "sidecar-refresh",
                scope: scope.clone(),
                action: format!("refreshed sidecar for {}", relativise(root, file)),
                ok: true,
            }),
            Err(e) => fixes.push(Fix {
                name: "sidecar-refresh",
                scope: scope.clone(),
                action: format!(
                    "failed to refresh sidecar for {}: {e:#}",
                    relativise(root, file)
                ),
                ok: false,
            }),
        }
    }
    Ok(())
}

/// Auto-prune `active-flow.toml` entries whose `slug` points at a
/// non-existent flow dir. Runs the standard exclusive-lock + bootstrap +
/// post-mutation containment-recheck pipeline. One fix entry per pruned
/// slug.
fn apply_active_prune(
    root: &Path,
    stale_slugs: &[String],
    integrity_args: &WriteIntegrityArgs,
    fixes: &mut Vec<Fix>,
) -> Result<()> {
    if stale_slugs.is_empty() {
        return Ok(());
    }
    let registry = active_flow_path(root);
    if !registry.exists() {
        // Nothing to prune — registry was deleted between the check and
        // the apply phase. Surface as a no-op ok-fix so callers don't
        // re-trigger.
        for slug in stale_slugs {
            fixes.push(Fix {
                name: "active-prune",
                scope: slug.clone(),
                action: "registry already absent".to_string(),
                ok: true,
            });
        }
        return Ok(());
    }
    let opts = write_integrity_opts(integrity_args);
    let allow_outside = integrity_args.allow_outside;
    let pruned: std::collections::HashSet<String> = stale_slugs.iter().cloned().collect();

    with_exclusive_lock(&registry, || {
        guard_write_path(&registry, allow_outside)?;
        let (mut doc, on_disk) = read_toml_with_source(&registry)?;
        let root_tbl = doc
            .as_table_mut()
            .context("active-flow.toml root is not a table")?;
        if let Some(arr) = root_tbl.get_mut("active").and_then(|v| v.as_array_mut()) {
            arr.retain(|entry| {
                let slug = entry
                    .as_table()
                    .and_then(|t| t.get("slug"))
                    .and_then(|v| v.as_str());
                match slug {
                    Some(s) => !pruned.contains(s),
                    None => true,
                }
            });
        }
        if !allow_outside {
            recheck_claude_containment(&registry)?;
        }
        write_doc_unless_unchanged(&registry, &doc, opts, Some(&on_disk))?;
        Ok(())
    })?;
    for slug in stale_slugs {
        fixes.push(Fix {
            name: "active-prune",
            scope: slug.clone(),
            action: format!("pruned active-flow registry entry `{slug}`"),
            ok: true,
        });
    }
    Ok(())
}

/// One aggregated line for registry rows holding a machine-local worktree. The
/// registry is tracked, so such a row publishes its path and misses on other
/// clones. Silent once every row is relative, so it adds nothing to a healthy
/// envelope.
fn machine_local_worktree_warning(root: &Path) -> Option<JsonValue> {
    let text = fs::read_to_string(active_flow_path(root)).ok()?;
    let doc = ActiveDoc::from_toml_str(&text).ok()?;
    let slugs: Vec<String> = doc
        .active
        .into_iter()
        .filter(|entry| {
            entry
                .binding
                .worktree
                .as_deref()
                .is_some_and(is_machine_local_worktree)
        })
        .map(|entry| entry.slug)
        .collect();
    let (first, rest) = slugs.split_first()?;
    let others = if rest.is_empty() {
        String::new()
    } else {
        format!(" and {} more", rest.len())
    };
    Some(JsonValue::String(format!(
        "registry worktree is machine-local for `{first}`{others}; `flow doctor --fix` rewrites \
         values under the main worktree and leaves the rest"
    )))
}

/// Slugs whose `binding.worktree` `--fix` would rewrite, in registry order, the
/// prune's `stale_slugs` excepted. An unreadable or malformed registry yields
/// none, as in `collect_stale_active_slugs`.
fn collect_worktree_rewrites(root: &Path, anchor: &Path, stale_slugs: &[String]) -> Vec<String> {
    let Ok(text) = fs::read_to_string(active_flow_path(root)) else {
        return Vec::new();
    };
    let Ok(doc) = ActiveDoc::from_toml_str(&text) else {
        return Vec::new();
    };
    doc.active
        .into_iter()
        .filter(|entry| !stale_slugs.contains(&entry.slug))
        .filter(|entry| {
            entry
                .binding
                .worktree
                .as_deref()
                .is_some_and(|stored| normalised_worktree(anchor, stored).is_some())
        })
        .map(|entry| entry.slug)
        .collect()
}

/// Rewrite the absolute `binding.worktree` values under `anchor` to their stored
/// spelling. One fix entry per rewritten row.
fn apply_worktree_rewrites(
    root: &Path,
    anchor: &Path,
    slugs: &[String],
    integrity_args: &WriteIntegrityArgs,
    fixes: &mut Vec<Fix>,
) -> Result<()> {
    if slugs.is_empty() {
        return Ok(());
    }
    let mut rewritten = Vec::new();
    mutate_active(&active_flow_path(root), integrity_args, |doc| {
        let rows = doc.get_mut("active").and_then(TomlValue::as_array_mut);
        for entry in rows.into_iter().flatten() {
            if normalise_entry_worktree(entry, anchor)
                && let Some(slug) = entry.get("slug").and_then(TomlValue::as_str)
            {
                rewritten.push(slug.to_string());
            }
        }
        Ok(())
    })?;
    for slug in rewritten {
        fixes.push(Fix {
            name: "active-worktree-relative",
            action: format!("rewrote registry entry `{slug}`'s worktree as repo-relative"),
            scope: slug,
            ok: true,
        });
    }
    Ok(())
}

/// Render the would-be fixes plan for `--fix --dry-run`. No FS mutation —
/// each entry is reported with the live-path "what would have happened" prose,
/// `ok=true` except a sidecar refresh the live path would refuse over CRLF.
fn dry_run_fix_plan(
    root: &Path,
    stale_sidecars: &[(PathBuf, String)],
    stale_slugs: &[String],
    worktree_rewrites: &[String],
    fixes: &mut Vec<Fix>,
) {
    for (file, scope) in stale_sidecars {
        let refusal = fs::read(file)
            .ok()
            .and_then(|bytes| refuse_crlf_stamp(file, &bytes).err());
        let action = match &refusal {
            Some(e) => format!(
                "would fail to refresh sidecar for {}: {e:#}",
                relativise(root, file)
            ),
            None => format!("would refresh sidecar for {}", relativise(root, file)),
        };
        fixes.push(Fix {
            name: "sidecar-refresh",
            scope: scope.clone(),
            action,
            ok: refusal.is_none(),
        });
    }
    for slug in stale_slugs {
        fixes.push(Fix {
            name: "active-prune",
            scope: slug.clone(),
            action: format!("would prune active-flow registry entry `{slug}`"),
            ok: true,
        });
    }
    for slug in worktree_rewrites {
        fixes.push(Fix {
            name: "active-worktree-relative",
            scope: slug.clone(),
            action: format!("would rewrite registry entry `{slug}`'s worktree as repo-relative"),
            ok: true,
        });
    }
}

pub(crate) fn dispatch(
    slug: Option<String>,
    fix: bool,
    dry_run: bool,
    integrity: WriteIntegrityArgs,
) -> Result<()> {
    if fix && integrity.verify_integrity {
        return Err(tagged_err(
            ErrorKind::Validation,
            None,
            "--fix repairs the mismatches --verify-integrity refuses, so the two cannot combine; \
             run `flow doctor` alone to see every sidecar check"
                .to_string(),
        ));
    }
    let root = repo_or_cwd_root()?;
    let flows_dir = root.join(".claude").join("flows");

    // 1. Discover the slug list under inspection.
    let slugs = discover_slugs(&flows_dir, slug.as_deref())?;

    // 2. Per-slug checks, accumulating stale sidecars for the optional --fix
    //    pass.
    let mut checks: Vec<Check> = Vec::new();
    let mut warnings: Vec<JsonValue> = Vec::new();
    let mut stale_sidecars: Vec<(PathBuf, String)> = Vec::new();
    for s in &slugs {
        let mut local_stale = check_one_flow(&root, s, &mut checks)?;
        stale_sidecars.append(&mut local_stale);
    }

    // 3. Global registry integrity check (independent of `slug` filter — a
    //    stale registry entry could point at any slug, and the check is
    //    cheap).
    let stale_slugs = collect_stale_active_slugs(&root)?;
    if stale_slugs.is_empty() {
        checks.push(Check::ok("active-flow-registry", "global"));
    } else {
        checks.push(Check::fail(
            "active-flow-registry",
            "global",
            format!(
                "{} stale entry/entries: {}",
                stale_slugs.len(),
                stale_slugs.join(", ")
            ),
        ));
    }

    // `--dry-run` without `--fix` is silently a no-op — the envelope's
    // `dry_run` field is computed as `dry_run && fix`, so passing only
    // `--dry-run` produces `dry_run: false`. Surface a clear warning so
    // callers don't wonder why the preview is empty. Doctor is JSON-only
    // (no stderr breadcrumb path), so warnings ride the envelope.
    if dry_run && !fix {
        warnings.push(JsonValue::String(
            "--dry-run has no effect without --fix; add --fix to preview changes".to_string(),
        ));
    }
    // 4. .gitignore warning — surfaced as a warning, not a check failure.
    let gitignore_hit = detect_gitignored_claude(&root);
    if let Some(line) = gitignore_hit.as_ref() {
        // gitignore-claude is a warning, NOT a check failure: the check
        // entry stays informational (`ok=true`) so the top-level envelope
        // `ok` doesn't flip on this surface. The actionable detail lives on
        // the warning string; the check entry pins coverage for docs/test
        // contracts asserting on `name=gitignore-claude`.
        checks.push(Check::ok("gitignore-claude", "global"));
        warnings.push(JsonValue::String(format!(
            ".gitignore masks .claude/ (line: `{line}`)"
        )));
    } else {
        checks.push(Check::ok("gitignore-claude", "global"));
    }

    // 5. Optional --fix pass.
    let mut fixes: Vec<Fix> = Vec::new();
    if fix {
        let anchor = registry_anchor(&root);
        let worktree_rewrites = collect_worktree_rewrites(&root, &anchor, &stale_slugs);
        if dry_run {
            dry_run_fix_plan(
                &root,
                &stale_sidecars,
                &stale_slugs,
                &worktree_rewrites,
                &mut fixes,
            );
        } else {
            apply_sidecar_fixes(&root, &stale_sidecars, &integrity, &mut fixes)?;
            apply_active_prune(&root, &stale_slugs, &integrity, &mut fixes)?;
            apply_worktree_rewrites(&root, &anchor, &worktree_rewrites, &integrity, &mut fixes)?;
        }
    }

    // Read after the fix pass, so a `--fix` reports only the rows it left.
    warnings.extend(machine_local_worktree_warning(&root));

    // 6. Compose and emit the final envelope.
    let ok = checks.iter().all(|c| c.ok);
    let checks_json: Vec<JsonValue> = checks.iter().map(Check::to_json).collect();
    let fixes_json: Vec<JsonValue> = fixes.iter().map(Fix::to_json).collect();
    let envelope = json!({
        "ok": ok,
        "dry_run": dry_run && fix,
        "checks": checks_json,
        "fixes_applied": fixes_json,
        "warnings": warnings,
    });
    // Only a `--fix` that changed files gets the write envelope's leniency.
    if fix && !dry_run && !fixes.is_empty() {
        print_json_compact(&envelope)
    } else {
        print_json_line(&envelope)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tampered digest fails the check and lands on the `--fix` list.
    #[test]
    fn a_tampered_task_store_sidecar_fails_and_stages_a_refresh() {
        // Sandboxed root: the mismatch re-check takes a shared lock, whose
        // lock file lives under the root's `.claude/.locks/`.
        crate::test_support::with_root(|root| {
            let store = root.join("tasks.toml");
            fs::write(&store, "schema_version = 1\n").unwrap();
            fs::write(
                sidecar_path(&store),
                format!("{}  tasks.toml\n", "0".repeat(64)),
            )
            .unwrap();

            let mut checks = Vec::new();
            let mut stale = Vec::new();
            push_sidecar_check(
                root,
                "feature-x",
                "tasks-sidecar",
                &store,
                &mut checks,
                &mut stale,
            )
            .unwrap();

            assert_eq!(checks.len(), 1);
            assert!(!checks[0].ok, "detail: {:?}", checks[0].detail);
            assert_eq!(stale, vec![(store, "feature-x".to_string())]);
        });
    }

    #[test]
    fn an_absent_task_store_skips_its_sidecar_check() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let store = root.join("tasks.toml");

        let mut checks = Vec::new();
        let mut stale = Vec::new();
        push_sidecar_check(
            root,
            "feature-x",
            "tasks-sidecar",
            &store,
            &mut checks,
            &mut stale,
        )
        .unwrap();

        assert!(checks[0].ok);
        assert!(
            checks[0]
                .detail
                .as_deref()
                .unwrap_or_default()
                .starts_with("skipped:")
        );
        assert!(stale.is_empty(), "got: {stale:?}");
    }
}
