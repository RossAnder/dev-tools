//! `tomlctl flow list [--status <s>] [--branch <b>] [--active-only] [--verify-integrity]
//! [--strict-read]`.
//!
//! Read-only enumeration of every `<root>/.claude/flows/<slug>/context.toml`
//! record:
//!
//! ```json
//! {"ok": true,
//!  "flows": [
//!   {"slug": "feature-x", "status": "in-progress", "updated": "2026-05-08",
//!    "plan_path": "docs/plans/feature-x.md", "branch": "feat/x",
//!    "scope": ["src/foo/**"]}
//!  ],
//!  "skipped": [
//!   {"path": ".claude/flows/broken/context.toml",
//!    "reason": "TOML parse error at line 1: invalid basic string"}
//!  ]}
//! ```
//!
//! Field contract:
//! - `slug`: directory name (always present).
//! - `status` / `updated` / `plan_path`: pulled from `context.toml`. Empty
//!   string when the field is absent (defensive — preserves shape stability
//!   across malformed inputs).
//! - `branch`: omitted entirely when the source key is absent.
//! - `scope`: always emitted; defaults to `[]` when absent (the field is
//!   structural to flow resolution and downstream readers expect array shape).
//!
//! Filter semantics:
//! - `--status <s>` / `--branch <s>` are exact-string predicates against the
//!   matching field.
//! - `--active-only` cross-references with `.claude/active-flow.toml`'s
//!   `[[active]].slug` set; a missing registry yields `[]`, matching the
//!   registry reader's "missing-registry-is-empty" semantics — no warning
//!   emitted because the read-only `flow active list` already surfaces the
//!   legacy-pointer warning at its own call site.
//!
//! Error tolerance: an unreadable or malformed `context.toml` does NOT abort
//! the list — it lands in `skipped` with a one-line `reason`, `ok` stays
//! true, and the filters never hide it. `--verify-integrity` adds a missing
//! or mismatched `.sha256` sidecar to those skip causes. `--strict-read`
//! escalates the first skip to a tagged error instead (`kind=integrity` for a
//! sidecar failure, `kind=parse` otherwise).

use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use serde_json::Value as JsonValue;

use crate::cli::ReadIntegrityArgs;
use crate::errors::{ErrorKind, tagged_err};
use crate::flow::active::active_flow_path;
use crate::flow::schema::{ActiveDoc, FlowProjection};
use crate::integrity::verify_integrity;
use crate::io::{
    read_dir_sorted, read_toml_reason, relativise, repo_or_cwd_root, with_shared_lock,
};
use crate::output::{Rows, print_report};

pub(crate) fn dispatch(
    status: Option<String>,
    branch: Option<String>,
    active_only: bool,
    integrity: ReadIntegrityArgs,
) -> Result<()> {
    let root = repo_or_cwd_root()?;
    let flows_dir = root.join(".claude").join("flows");

    // Optional active-only cross-reference. Compute the active-slug set ONCE
    // up front (cheaper than a per-flow lookup) and pass it down as
    // `Option<HashSet<String>>` — `None` means "no filter".
    let active_filter = if active_only {
        Some(load_active_slug_set(&root)?)
    } else {
        None
    };

    let (records, skipped) = enumerate_flows(
        &root,
        &flows_dir,
        integrity.verify_integrity,
        integrity.strict_read,
        &mut |_| true,
    )?;

    let mut out: Vec<JsonValue> = Vec::with_capacity(records.len());
    for rec in records {
        if let Some(want) = status.as_deref()
            && rec.status.as_deref() != Some(want)
        {
            continue;
        }
        if let Some(want) = branch.as_deref()
            && rec.branch.as_deref() != Some(want)
        {
            continue;
        }
        if let Some(set) = active_filter.as_ref()
            && !set.contains(&rec.slug)
        {
            continue;
        }
        out.push(rec.to_json());
    }

    print_report(envelope(out, skipped), Rows::Field("flows"))
}

/// Every flow under `<root>/.claude/flows` whose slug `keep` accepts, in the
/// `flow list` envelope, with no other filters and no integrity checks. `keep`
/// runs before a flow's `context.toml` is read, so a rejected flow costs no
/// read and never lands in `skipped`.
pub(crate) fn list_all(root: &Path, mut keep: impl FnMut(&str) -> bool) -> Result<JsonValue> {
    let flows_dir = root.join(".claude").join("flows");
    let (records, skipped) = enumerate_flows(root, &flows_dir, false, false, &mut keep)?;
    let flows = records.iter().map(FlowRecord::to_json).collect();
    Ok(envelope(flows, skipped))
}

fn envelope(flows: Vec<JsonValue>, skipped: Vec<JsonValue>) -> JsonValue {
    serde_json::json!({"ok": true, "flows": flows, "skipped": skipped})
}

/// One flow's listed projection — not a full `context.toml` deserialisation,
/// just the fields the `flow list` contract surfaces. Kept as a struct
/// (rather than building the JSON inline during the walk) so the filter
/// arms above operate on typed fields rather than `JsonValue::get` chains.
struct FlowRecord {
    slug: String,
    status: Option<String>,
    updated: Option<String>,
    plan_path: Option<String>,
    branch: Option<String>,
    scope: Vec<String>,
}

impl FlowRecord {
    fn to_json(&self) -> JsonValue {
        let mut obj = serde_json::Map::new();
        obj.insert("slug".to_string(), JsonValue::String(self.slug.clone()));
        obj.insert(
            "status".to_string(),
            JsonValue::String(self.status.clone().unwrap_or_default()),
        );
        obj.insert(
            "updated".to_string(),
            JsonValue::String(self.updated.clone().unwrap_or_default()),
        );
        obj.insert(
            "plan_path".to_string(),
            JsonValue::String(self.plan_path.clone().unwrap_or_default()),
        );
        // `branch` is omitted entirely when absent — matches the documented
        // record shape (`branch?` in the plan's output schema). Empty string
        // would be ambiguous with "intentionally empty branch", so we skip
        // the key altogether.
        if let Some(b) = self.branch.as_deref() {
            obj.insert("branch".to_string(), JsonValue::String(b.to_string()));
        }
        let scope_arr: Vec<JsonValue> = self.scope.iter().cloned().map(JsonValue::String).collect();
        obj.insert("scope".to_string(), JsonValue::Array(scope_arr));
        JsonValue::Object(obj)
    }
}

/// Walk `<root>/.claude/flows/*/context.toml` (one level deep) and emit one
/// `FlowRecord` per readable context.toml plus one `skipped` entry per
/// unreadable one. A missing flows dir yields two empty lists (a fresh clone
/// with no flows yet is not an error). A slug `keep` rejects is passed over
/// before any of its files is touched.
fn enumerate_flows(
    root: &Path,
    flows_dir: &Path,
    verify: bool,
    strict_read: bool,
    keep: &mut dyn FnMut(&str) -> bool,
) -> Result<(Vec<FlowRecord>, Vec<JsonValue>)> {
    crate::layout::require_migrated(root)?;
    if !flows_dir.exists() {
        return Ok((Vec::new(), Vec::new()));
    }
    let mut records: Vec<FlowRecord> = Vec::new();
    let mut skipped: Vec<JsonValue> = Vec::new();
    let entries = read_dir_sorted(flows_dir)?;
    for entry in entries {
        let path = entry.path();
        let Some(slug) = path
            .file_name()
            .and_then(|n| n.to_str())
            .map(str::to_string)
        else {
            continue;
        };
        if !keep(&slug) || !path.is_dir() {
            continue;
        }
        let ctx_path = path.join("context.toml");
        if !ctx_path.exists() {
            // A flow directory without a context.toml is structurally
            // incomplete (no record to surface) but not an error — `flow
            // doctor` is the proper check for that invariant. Skip silently.
            continue;
        }
        let outcome = if verify {
            // Shared lock: a writer persists sidecar and TOML separately, so an
            // unlocked read can pair a new sidecar with the old TOML.
            with_shared_lock(&ctx_path, || match verify_integrity(&ctx_path) {
                Ok(()) => Ok(read_context_record(&ctx_path, &slug)),
                Err(e) if strict_read => Err(e),
                Err(e) => Ok(Err(format!("{e:#}"))),
            })?
        } else {
            read_context_record(&ctx_path, &slug)
        };
        match outcome {
            Ok(rec) => records.push(rec),
            Err(reason) => {
                if strict_read {
                    return Err(tagged_err(
                        ErrorKind::Parse,
                        Some(ctx_path.clone()),
                        format!("parsing {}: {}", ctx_path.display(), reason),
                    ));
                }
                skipped.push(serde_json::json!({
                    "path": relativise(root, &ctx_path),
                    "reason": reason,
                }));
            }
        }
    }
    Ok((records, skipped))
}

/// Read and project a single flow's `context.toml`, or say in one line why
/// it could not be — the `reason` a `skipped` entry carries.
fn read_context_record(path: &Path, slug: &str) -> std::result::Result<FlowRecord, String> {
    let doc = read_toml_reason(path)?;
    // Route through the shared `FlowProjection` parse so list and resolve
    // consume one canonical projection.
    let proj = FlowProjection::from_toml_value(&doc)
        .ok_or_else(|| "context.toml root is not a table".to_string())?;
    Ok(FlowRecord {
        slug: slug.to_string(),
        status: proj.status,
        updated: proj.updated,
        plan_path: proj.plan_path,
        branch: proj.branch,
        scope: proj.scope,
    })
}

/// Load the set of slugs from `<root>/.claude/active-flow.toml` for the
/// `--active-only` cross-reference. Missing file → empty set (a missing
/// registry behaves like an empty registry). A malformed
/// registry is tolerated as empty — `flow active list` is the proper
/// surface for the legacy/parse-warning paths, and silently treating
/// breakage as "no active flows" here keeps `flow list --active-only` from
/// becoming a second warning channel for the same condition.
fn load_active_slug_set(root: &Path) -> Result<std::collections::HashSet<String>> {
    let registry = active_flow_path(root);
    let mut set = std::collections::HashSet::new();
    if !registry.exists() {
        return Ok(set);
    }
    let s = match fs::read_to_string(&registry) {
        Ok(s) => s,
        // Race: the file existed at the `.exists()` check but disappeared
        // before we could read it. Treat as empty — matching the missing-file
        // branch above — so the cross-reference degrades gracefully rather
        // than aborting `flow list --active-only`.
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(set),
        Err(e) => {
            return Err(anyhow::Error::new(e))
                .with_context(|| format!("reading {}", registry.display()));
        }
    };
    // Route through the canonical schema parser so this module and
    // `flow::resolve` share one source of truth for the registry's wire
    // shape. Malformed TOML degrades to "no active flows".
    let doc = match ActiveDoc::from_toml_str(&s) {
        Ok(d) => d,
        Err(_) => return Ok(set),
    };
    for entry in doc.active {
        set.insert(entry.slug);
    }
    Ok(set)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_all_reports_flows_and_skips() {
        let tmp = tempfile::tempdir().unwrap();
        let flows = tmp.path().join(".claude").join("flows");
        fs::create_dir_all(flows.join("good")).unwrap();
        fs::create_dir_all(flows.join("bad")).unwrap();
        fs::write(
            flows.join("good").join("context.toml"),
            "status = \"in-progress\"\n",
        )
        .unwrap();
        fs::write(flows.join("bad").join("context.toml"), "status = \"oops\n").unwrap();
        fs::write(
            tmp.path().join(crate::layout::LAYOUT_STAMP),
            crate::layout::LAYOUT_STAMP_CONTENT,
        )
        .unwrap();

        let out = list_all(tmp.path(), |_| true).unwrap();
        assert_eq!(out["ok"], true);
        assert_eq!(out["flows"].as_array().unwrap().len(), 1);
        assert_eq!(out["flows"][0]["slug"], "good");
        assert_eq!(out["skipped"].as_array().unwrap().len(), 1);

        let kept = list_all(tmp.path(), |slug| slug == "good").unwrap();
        assert_eq!(kept["flows"].as_array().unwrap().len(), 1);
        assert_eq!(
            kept["skipped"].as_array().unwrap().len(),
            0,
            "a rejected flow is never read"
        );
    }
}
