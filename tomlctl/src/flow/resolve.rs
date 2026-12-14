//! `tomlctl flow resolve` — the 6-step flow resolution keystone.
//!
//! Read-only. Composes primitives via internal Rust calls (NOT
//! subprocesses): the `.claude/active-flow.toml` parser is mirrored from
//! `flow::active`, and the staleness arithmetic mirrors `flow::stale`.
//!
//! # Source enum
//!
//! Six emission paths plus the terminal "none" outcome. The step-2
//! scope-glob hit carries its own `source = "scope-glob"` rather than
//! folding into `branch-match`: branch-match scans `.claude/flows/*` and
//! filters by `branch`, whereas scope-glob filters by `--path` against
//! each flow's `scope`. Test fixtures pin the `scope-glob` literal, so
//! collapsing the two strings breaks the suite.
//!
//! `plan-path-arg` is scope-glob's precursor rather than a case of it: a
//! `--path` equal to a flow's own `plan_path` names that flow outright,
//! and it must settle the pick before a glob that several flows' scopes
//! answer to can report a tie.
//!
//! Step-6 ("none") emits literal `source = "none"` with `resolved: false`.
//! `prompt-required` is a reserved string this resolver never emits.
//!
//! # Read integrity
//!
//! Honours `--verify-integrity`, applied to the active-flow registry on the
//! step-3/4 paths and to the resolved `context.toml`. A `--flow <slug>`
//! whose `context.toml` is missing is a tagged `kind=not_found` error
//! whether or not `--strict-read` is set; it never falls through to a
//! later step.

use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{Context, Result};
use globset::{Glob, GlobSet, GlobSetBuilder};
use serde_json::{Value as JsonValue, json};
use toml::Value as TomlValue;

use crate::cli::{ReadIntegrityArgs, read_integrity_opts};
use crate::errors::{ErrorKind, tagged_err};
use crate::flow::active::{WorktreeQuery, active_flow_path};
use crate::flow::artifacts::CanonicalArtifacts;
use crate::flow::schema::{ActiveDoc, ActiveEntry, FlowProjection};
use crate::integrity::{IntegrityOpts, maybe_verify_integrity};
use crate::io::{
    read_dir_sorted, read_toml, recorded_under_root, relativise, repo_or_cwd_root, with_shared_lock,
};
use crate::output::print_json_line;
use crate::time::{parse_iso_to_date, today_utc_date};

// ---------------------------------------------------------------------------
// Source enum
// ---------------------------------------------------------------------------

/// Typed envelope `source` field. `as_str` produces the exact wire
/// strings the JSON envelope carries — changing one changes the wire
/// format.
///
/// Variants correspond to the resolve algorithm's seven emission paths:
/// `explicit-flag`, `plan-path-arg`, `scope-glob`, `active-binding`,
/// `active-latest`, `branch-match`, and the terminal `none`. The reserved
/// `prompt-required` string has no variant because nothing emits it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ResolveSource {
    ExplicitFlag,
    PlanPathArg,
    ScopeGlob,
    ActiveBinding,
    ActiveLatest,
    BranchMatch,
    None,
}

impl ResolveSource {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            ResolveSource::ExplicitFlag => "explicit-flag",
            ResolveSource::PlanPathArg => "plan-path-arg",
            ResolveSource::ScopeGlob => "scope-glob",
            ResolveSource::ActiveBinding => "active-binding",
            ResolveSource::ActiveLatest => "active-latest",
            ResolveSource::BranchMatch => "branch-match",
            ResolveSource::None => "none",
        }
    }
}

// ---------------------------------------------------------------------------
// Public entry point
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
pub(crate) fn dispatch(
    flow: Option<String>,
    path: Vec<PathBuf>,
    branch: Option<String>,
    worktree: Option<PathBuf>,
    with_staleness: bool,
    _json: bool,
    integrity: ReadIntegrityArgs,
) -> Result<()> {
    let root = repo_or_cwd_root()?;
    let opts = read_integrity_opts(&integrity);

    let envelope = resolve(
        &root,
        flow.as_deref(),
        &path,
        branch.as_deref(),
        worktree.as_deref(),
        with_staleness,
        opts,
    )?;
    print_json_line(&envelope)
}

// ---------------------------------------------------------------------------
// Resolution algorithm
// ---------------------------------------------------------------------------

/// Top-level resolver. Returns the JSON envelope ready for stdout.
///
/// Steps (per `docs/plans/flow-tracking-overhaul.md` Task 10):
/// 1. `--flow <slug>`     → `source = "explicit-flag"` if `context.toml` exists,
///    a `kind=not_found` error otherwise.
/// 2. scope-glob match     → `source = "scope-glob"` on a unique hit.
/// 3. active-binding match → `source = "active-binding"` on a unique hit.
/// 4. active-latest        → `source = "active-latest"` (registry non-empty).
/// 5. branch-match         → `source = "branch-match"` (registry empty path).
/// 6. none                 → `source = "none"`, `resolved: false`.
///
/// Step 1b sits between 1 and 2: a `--path` equal to a flow's `plan_path`
/// emits `source = "plan-path-arg"`.
#[allow(clippy::too_many_arguments)]
fn resolve(
    root: &Path,
    flow: Option<&str>,
    paths: &[PathBuf],
    branch: Option<&str>,
    worktree: Option<&Path>,
    with_staleness: bool,
    opts: IntegrityOpts,
) -> Result<JsonValue> {
    let mut warnings: Vec<String> = Vec::new();

    // Step 1: explicit --flow.
    if let Some(slug) = flow {
        let ctx = context_path_for(root, slug);
        if ctx.exists() {
            return build_resolved_envelope(
                root,
                slug,
                ResolveSource::ExplicitFlag,
                false,
                Vec::new(),
                with_staleness,
                opts,
                &mut warnings,
            );
        }
        // Never falls through: a later step would bind some other flow, and
        // the caller would write that flow's stores believing they were its own.
        return Err(tagged_err(
            ErrorKind::NotFound,
            Some(ctx.clone()),
            format!(
                "explicit --flow {slug}: context.toml does not exist at {}",
                ctx.display()
            ),
        ));
    }

    // Enumerate all on-disk flows once for steps 1b, 2 and 5.
    let flows = enumerate_flows(root)?;

    // Step 1b: a `--path` that IS a flow's plan document. Ahead of step 2
    // because the two rules disagree on the case that motivated this one:
    // several flows' scope globs cover `docs/plans/**`, so the glob sweep
    // reports a tie over a path that names exactly one flow's plan.
    if !paths.is_empty() {
        let wanted: Vec<String> = paths.iter().map(|p| comparable_path(root, p)).collect();
        let hits: Vec<&FlowSummary> = flows
            .iter()
            .filter(|f| !f.is_complete())
            .filter(|f| match f.plan_path.as_deref().filter(|p| !p.is_empty()) {
                Some(plan) => {
                    let plan = comparable_path(root, Path::new(plan));
                    wanted.contains(&plan)
                }
                None => false,
            })
            .collect();
        match hits.len() {
            0 => { /* fall through to the scope globs */ }
            1 => {
                let slug = hits[0].slug.clone();
                return build_resolved_envelope(
                    root,
                    &slug,
                    ResolveSource::PlanPathArg,
                    false,
                    Vec::new(),
                    with_staleness,
                    opts,
                    &mut warnings,
                );
            }
            _ => {
                // Two flows recording the same plan document: no path arg
                // settles it, so the tie is the honest answer.
                let tie: Vec<String> = hits.iter().map(|f| f.slug.clone()).collect();
                return build_unresolved_envelope_with_ties(
                    ResolveSource::PlanPathArg,
                    tie,
                    warnings,
                );
            }
        }
    }

    // Step 2: scope-glob match.
    if !paths.is_empty() {
        // Route through the cached `scope_set` (built once in
        // `enumerate_flows`) — each candidate gets a single
        // `GlobSet::is_match` sweep per caller path.
        let candidates: Vec<&FlowSummary> = flows
            .iter()
            .filter(|f| !f.is_complete())
            .filter(|f| match &f.scope_set {
                Some(set) => paths.iter().any(|p| set.is_match(p)),
                None => false,
            })
            .collect();
        match candidates.len() {
            0 => { /* fall through */ }
            1 => {
                let slug = candidates[0].slug.clone();
                return build_resolved_envelope(
                    root,
                    &slug,
                    ResolveSource::ScopeGlob,
                    false,
                    Vec::new(),
                    with_staleness,
                    opts,
                    &mut warnings,
                );
            }
            _ => {
                let tie: Vec<String> = candidates.iter().map(|f| f.slug.clone()).collect();
                // Multiple matches → "tie surfaced via tie_candidates". The
                // plan body says "exactly one match → use it; multiple →
                // tie surfaced; zero → next step." We surface the tie as a
                // resolved=false envelope so the caller can present the
                // candidates to the user — a tie is not a resolution.
                return build_unresolved_envelope_with_ties(
                    ResolveSource::ScopeGlob,
                    tie,
                    warnings,
                );
            }
        }
    }

    // Step 3 + 4: registry consultation.
    let registry_path = active_flow_path(root);
    let registry_entries = if registry_path.exists() {
        // Honour --verify-integrity on the registry. The verify and the read
        // share one shared lock so they observe a single (TOML, sidecar) pair.
        if opts.verify_on_read {
            with_shared_lock(&registry_path, || {
                maybe_verify_integrity(&registry_path, opts)
                    .with_context(|| format!("verifying {}", registry_path.display()))?;
                load_active_entries(&registry_path, &mut warnings)
            })?
        } else {
            load_active_entries(&registry_path, &mut warnings)?
        }
    } else {
        Vec::new()
    };

    let registry_entries: Vec<ActiveEntry> = registry_entries
        .into_iter()
        .filter(|e| !flows.iter().any(|f| f.slug == e.slug && f.is_complete()))
        .collect();

    if !registry_entries.is_empty() {
        // Step 3: best-binding match. When neither --branch nor --worktree is
        // supplied, step-3 has nothing to score against — emit a breadcrumb
        // warning before falling through to step-4 so callers don't wonder
        // why active-binding never fires.
        if branch.is_none() && worktree.is_none() {
            warnings.push(
                "step-3 binding-match skipped: no --branch or --worktree provided".to_string(),
            );
        }
        let worktree_query = worktree.map(|want| WorktreeQuery::new(root, want));
        if let Some(best) = best_binding_match(&registry_entries, branch, worktree_query.as_ref()) {
            // Confirm the resolved flow's context.toml actually exists; if
            // not, surface a warning and fall through.
            let ctx = context_path_for(root, &best.slug);
            if ctx.exists() {
                return build_resolved_envelope(
                    root,
                    &best.slug,
                    ResolveSource::ActiveBinding,
                    false,
                    Vec::new(),
                    with_staleness,
                    opts,
                    &mut warnings,
                );
            } else {
                warnings.push(format!(
                    "active-binding match {slug} has no context.toml at {path}; falling through",
                    slug = best.slug,
                    path = relativise(root, &ctx)
                ));
            }
        }

        // Step 4: active-latest by `last_used`.
        if let Some(latest) = pick_active_latest(&registry_entries, &mut warnings) {
            let ctx = context_path_for(root, &latest.slug);
            if ctx.exists() {
                return build_resolved_envelope(
                    root,
                    &latest.slug,
                    ResolveSource::ActiveLatest,
                    false,
                    Vec::new(),
                    with_staleness,
                    opts,
                    &mut warnings,
                );
            } else {
                warnings.push(format!(
                    "active-latest candidate {slug} has no context.toml at {path}; falling through",
                    slug = latest.slug,
                    path = relativise(root, &ctx)
                ));
            }
        }
    }

    // Step 5: branch-match (registry empty OR no usable active entry).
    if let Some(want_branch) = branch {
        let mut branch_hits: Vec<&FlowSummary> = flows
            .iter()
            .filter(|f| !f.is_complete())
            .filter(|f| f.branch.as_deref() == Some(want_branch))
            .collect();
        if !branch_hits.is_empty() {
            // Sort by `updated` descending — newest first.
            branch_hits.sort_by(|a, b| b.updated.cmp(&a.updated));
            // Tie detection: multiple flows share the same most-recent `updated`.
            let top_updated = branch_hits[0].updated.clone();
            let tied: Vec<&&FlowSummary> = branch_hits
                .iter()
                .filter(|f| f.updated == top_updated)
                .collect();
            let chosen_slug = branch_hits[0].slug.clone();
            let tie_slugs: Vec<String> = if tied.len() > 1 {
                tied.iter().map(|f| f.slug.clone()).collect()
            } else {
                Vec::new()
            };
            let ties_broken = tie_slugs.len() > 1;
            if ties_broken {
                warnings.push(format!(
                    "{n} flows tied on branch+updated — picked {chosen}; pass --flow to disambiguate",
                    n = tie_slugs.len(),
                    chosen = chosen_slug,
                ));
            }
            return build_resolved_envelope(
                root,
                &chosen_slug,
                ResolveSource::BranchMatch,
                ties_broken,
                tie_slugs,
                with_staleness,
                opts,
                &mut warnings,
            );
        }
    }

    // Step 6: none.
    warnings.push("no flow resolves; user prompt required".to_string());
    // Route through `ResolveEnvelope::unresolved` so the unresolved
    // shape is built once. `tie_candidates` empty → `ties_broken` is false
    // (the unresolved ctor anchors `ties_broken` on the tie list emptiness).
    Ok(ResolveEnvelope::unresolved(ResolveSource::None, Vec::new(), warnings).to_json())
}

// ---------------------------------------------------------------------------
// Envelope construction
// ---------------------------------------------------------------------------

/// Typed envelope for the resolved-flow output. Field order in the
/// emitted JSON matches the `to_json` build order exactly — that order
/// is the wire format. Both `build_resolved_envelope` and
/// `build_unresolved_envelope_with_ties` emit through this struct, so a
/// schema addition is one named field plus one `obj.insert(...)`.
struct ResolveEnvelope {
    resolved: bool,
    slug: Option<String>,
    source: ResolveSource,
    ties_broken: bool,
    tie_candidates: Vec<String>,
    context_path: Option<String>,
    artifacts: Option<CanonicalArtifacts>,
    plan_path: Option<String>,
    scope: Option<Vec<String>>,
    branch: Option<String>,
    status: Option<String>,
    stale: Option<JsonValue>,
    warnings: Vec<String>,
}

impl ResolveEnvelope {
    /// Build the envelope for the terminal `none` outcome (step 6) and
    /// the step-2 tie path. These envelopes intentionally carry only
    /// the five "outcome-class" fields (`resolved`, `source`,
    /// `ties_broken`, `tie_candidates`, `warnings`) — the rest stay
    /// unset and are skipped in `to_json`.
    fn unresolved(
        source: ResolveSource,
        tie_candidates: Vec<String>,
        warnings: Vec<String>,
    ) -> Self {
        Self {
            resolved: false,
            slug: None,
            source,
            ties_broken: !tie_candidates.is_empty(),
            tie_candidates,
            context_path: None,
            artifacts: None,
            plan_path: None,
            scope: None,
            branch: None,
            status: None,
            stale: None,
            warnings,
        }
    }

    /// Build the JSON object preserving the canonical key order:
    /// `resolved, slug, source, ties_broken, tie_candidates,
    /// context_path, artifacts, plan_path, scope, branch, status,
    /// stale, warnings`. Optional fields are emitted as JSON `null`
    /// when unset on the resolved path; on the unresolved path the
    /// post-`source`/`tie_candidates` fields are omitted entirely.
    /// Naming-convention exception: `to_json` consumes `self` (rather
    /// than `into_json`) to mirror the existing `to_json` shape on
    /// `CanonicalArtifacts` and `Check` / `Fix` in `flow::doctor`.
    #[allow(clippy::wrong_self_convention)]
    fn to_json(self) -> JsonValue {
        let mut obj = serde_json::Map::new();
        obj.insert("resolved".to_string(), JsonValue::Bool(self.resolved));
        // Resolved-side: every field present (slug, context_path, etc).
        // Unresolved-side: skip post-source structural fields.
        if self.resolved {
            obj.insert(
                "slug".to_string(),
                JsonValue::String(self.slug.unwrap_or_default()),
            );
        }
        obj.insert(
            "source".to_string(),
            JsonValue::String(self.source.as_str().to_string()),
        );
        obj.insert("ties_broken".to_string(), JsonValue::Bool(self.ties_broken));
        let ties: Vec<JsonValue> = self
            .tie_candidates
            .into_iter()
            .map(JsonValue::String)
            .collect();
        obj.insert("tie_candidates".to_string(), JsonValue::Array(ties));
        if self.resolved {
            obj.insert(
                "context_path".to_string(),
                JsonValue::String(self.context_path.unwrap_or_default()),
            );
            obj.insert(
                "artifacts".to_string(),
                self.artifacts
                    .map(|a| a.to_json())
                    .unwrap_or(JsonValue::Null),
            );
            obj.insert(
                "plan_path".to_string(),
                self.plan_path
                    .map(JsonValue::String)
                    .unwrap_or(JsonValue::Null),
            );
            let scope_arr: Vec<JsonValue> = self
                .scope
                .unwrap_or_default()
                .into_iter()
                .map(JsonValue::String)
                .collect();
            obj.insert("scope".to_string(), JsonValue::Array(scope_arr));
            obj.insert(
                "branch".to_string(),
                self.branch
                    .map(JsonValue::String)
                    .unwrap_or(JsonValue::Null),
            );
            obj.insert(
                "status".to_string(),
                self.status
                    .map(JsonValue::String)
                    .unwrap_or(JsonValue::Null),
            );
            obj.insert("stale".to_string(), self.stale.unwrap_or(JsonValue::Null));
        }
        let warnings_json: Vec<JsonValue> =
            self.warnings.into_iter().map(JsonValue::String).collect();
        obj.insert("warnings".to_string(), JsonValue::Array(warnings_json));
        JsonValue::Object(obj)
    }
}

/// Render the full resolved envelope. Reads the resolved flow's
/// `context.toml` to populate the projection (status, branch, scope,
/// plan_path, artifacts). Surfaces missing artifacts in `warnings`.
#[allow(clippy::too_many_arguments)]
fn build_resolved_envelope(
    root: &Path,
    slug: &str,
    source: ResolveSource,
    ties_broken: bool,
    tie_candidates: Vec<String>,
    with_staleness: bool,
    opts: IntegrityOpts,
    warnings: &mut Vec<String>,
) -> Result<JsonValue> {
    let context_path = context_path_for(root, slug);

    // Read the resolved context.toml. Honour --verify-integrity here so
    // the caller catches a tampered context before downstream consumption;
    // the verify and the read share one shared lock.
    let doc = if opts.verify_on_read && context_path.exists() {
        with_shared_lock(&context_path, || {
            maybe_verify_integrity(&context_path, opts)
                .with_context(|| format!("verifying {}", context_path.display()))?;
            read_toml(&context_path)
        })?
    } else {
        read_toml(&context_path)?
    };
    let table = doc.as_table().ok_or_else(|| {
        tagged_err(
            ErrorKind::Parse,
            Some(context_path.clone()),
            format!(
                "context.toml at {} root is not a table",
                context_path.display()
            ),
        )
    })?;

    // Project the surface fields.
    let plan_path_v = table
        .get("plan_path")
        .and_then(|v| v.as_str())
        .map(str::to_string);
    let branch_v = table
        .get("branch")
        .and_then(|v| v.as_str())
        .map(str::to_string);
    let status_v = table
        .get("status")
        .and_then(|v| v.as_str())
        .map(str::to_string);
    let scope_v: Vec<String> = table
        .get("scope")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default();

    // Artifacts: prefer the explicit [artifacts] block; fall back to the
    // canonical computation when absent.
    let artifacts = read_or_compute_artifacts(root, table, slug, warnings);

    // Warn on artifact files that are referenced but absent from disk.
    // A missing `tasks` store warns only when the plan declares a task
    // section: a plan with none legitimately has no store, and every flow
    // predating the store would otherwise warn in every carrier's bootstrap
    // summary. The plan is scanned only once a store is found missing.
    let mut expects_tasks: Option<bool> = None;
    for (key, rel) in artifacts.to_pairs() {
        let abs = root.join(rel);
        if abs.exists() {
            continue;
        }
        if key == "tasks"
            && !*expects_tasks.get_or_insert_with(|| plan_declares_tasks_in(slug, &doc))
        {
            continue;
        }
        warnings.push(format!("artifact missing: {key} at {rel}"));
    }

    // Optional staleness annotation.
    let stale_v = if with_staleness {
        Some(compute_staleness(table))
    } else {
        Some(JsonValue::Null)
    };

    let envelope = ResolveEnvelope {
        resolved: true,
        slug: Some(slug.to_string()),
        source,
        ties_broken,
        tie_candidates,
        context_path: Some(relativise(root, &context_path)),
        artifacts: Some(artifacts),
        plan_path: plan_path_v,
        scope: Some(scope_v),
        branch: branch_v,
        status: status_v,
        stale: stale_v,
        warnings: warnings.clone(),
    };
    Ok(envelope.to_json())
}

/// Tie-detection envelope for the step-2 multi-match case. The plan body
/// says "multiple → tie surfaced": we surface as a `resolved=false`
/// envelope carrying the tied slugs in `tie_candidates`.
fn build_unresolved_envelope_with_ties(
    source: ResolveSource,
    tie_candidates: Vec<String>,
    mut warnings: Vec<String>,
) -> Result<JsonValue> {
    warnings.push(format!(
        "{src} match has multiple candidates; tie_candidates surfaced",
        src = source.as_str()
    ));
    Ok(ResolveEnvelope::unresolved(source, tie_candidates, warnings).to_json())
}

// ---------------------------------------------------------------------------
// Artifacts projection
// ---------------------------------------------------------------------------

/// Prefer explicit `[artifacts]` when present and well-shaped; fall back to
/// the canonical computation otherwise. A partial `[artifacts]` block (some
/// keys present, some absent) gets the missing keys filled from the
/// canonical computation — that's the most defensible behaviour for a
/// hand-edited file that left out a key.
///
/// A recorded value that does not resolve under `root` takes that same
/// fallback, with a warning: a carrier binds `--file` flags from this
/// envelope, so an escaping value would cross from file-controlled data onto
/// a command line unchecked. The canonical fallback is contained by
/// construction, so containment costs a well-formed context nothing.
fn read_or_compute_artifacts(
    root: &Path,
    table: &toml::map::Map<String, TomlValue>,
    slug: &str,
    warnings: &mut Vec<String>,
) -> CanonicalArtifacts {
    let canonical = CanonicalArtifacts::for_slug(slug);
    let Some(arts_tbl) = table.get("artifacts").and_then(|v| v.as_table()) else {
        return canonical;
    };
    let mut pluck = |key: &str, fallback: &str| -> String {
        let Some(recorded) = arts_tbl.get(key).and_then(|v| v.as_str()) else {
            return fallback.to_string();
        };
        // An empty value joins to the root itself, so containment admits it —
        // but a carrier would bind it to `--file` as an empty argument. It
        // records no path at all, which is the missing-key case spelled
        // differently, so it takes the same silent fallback.
        if recorded.is_empty() {
            return fallback.to_string();
        }
        if !recorded_under_root(root, Path::new(recorded)) {
            warnings.push(format!(
                "artifact outside repo root: {key} at {recorded} — using {fallback}"
            ));
            return fallback.to_string();
        }
        recorded.to_string()
    };
    CanonicalArtifacts {
        review_ledger: pluck("review_ledger", &canonical.review_ledger),
        optimise_findings: pluck("optimise_findings", &canonical.optimise_findings),
        execution_record: pluck("execution_record", &canonical.execution_record),
        plan_review_findings: pluck("plan_review_findings", &canonical.plan_review_findings),
        tasks: pluck("tasks", &canonical.tasks),
    }
}

/// True when the flow's plan document carries a `## Tasks` section, which is
/// what separates a flow that legitimately has no task store from one whose
/// store is absent where it is expected. The document is resolved through the
/// plan-path seam `tasks` owns: a recorded value is file-controlled input, and
/// scanning one verbatim answers "does this file hold a `## Tasks` heading"
/// for any path on the machine. A refused, absent or unreadable plan reads as
/// "no task section", so the quiet answer is the default. The scan is
/// `tasks::markdown`'s, the one the store's own parsers run, so both agree on
/// which lines can be a heading.
pub(super) fn plan_declares_tasks(slug: &str) -> bool {
    crate::tasks::context_plan_path(slug).is_ok_and(|path| declares_tasks_section(&path))
}

/// `plan_declares_tasks` over the flow's already-parsed `context.toml`.
pub(super) fn plan_declares_tasks_in(slug: &str, context: &TomlValue) -> bool {
    crate::tasks::context_plan_path_in(slug, context)
        .is_ok_and(|path| declares_tasks_section(&path))
}

fn declares_tasks_section(plan: &Path) -> bool {
    let Ok(src) = std::fs::read_to_string(plan) else {
        return false;
    };
    crate::tasks::markdown::sections(&src)
        .iter()
        .any(|section| section.title == "Tasks")
}

// ---------------------------------------------------------------------------
// Active-flow registry parsing (delegates to flow::schema for the canonical
// typed projection).
// ---------------------------------------------------------------------------

fn load_active_entries(file: &Path, warnings: &mut Vec<String>) -> Result<Vec<ActiveEntry>> {
    // Align with `flow::doctor`'s silent-zero behaviour on a malformed
    // registry: surface zero entries (as a breadcrumb) so resolve falls
    // through to step-5 instead of hard-erroring on a corrupt file.
    let doc = match read_toml(file) {
        Ok(d) => d,
        Err(e) => {
            warnings.push(format!(
                "active-flow.toml unreadable — falling through to step-5; {e}"
            ));
            return Ok(Vec::new());
        }
    };
    Ok(ActiveDoc::from_toml_value(&doc).active)
}

/// Pick the registry entry whose binding best matches the caller's
/// `--branch` / `--worktree` filters. Returns `None` when no entry matches
/// or when there's a tie at the top score (so the caller can fall through
/// to step 4). Scoring: +1 for each filter that's both supplied AND matches
/// the entry's binding. An entry with no binding scores 0. The caller's
/// `--scope` is not threaded here (resolve has no `--scope` arg of its own;
/// scope-glob is step 2's surface).
fn best_binding_match(
    entries: &[ActiveEntry],
    want_branch: Option<&str>,
    want_worktree: Option<&WorktreeQuery>,
) -> Option<ActiveEntry> {
    if want_branch.is_none() && want_worktree.is_none() {
        return None;
    }
    let mut scored: Vec<(u32, &ActiveEntry)> = Vec::with_capacity(entries.len());
    for entry in entries {
        let mut score: u32 = 0;
        if let Some(want) = want_branch
            && entry.binding.branch.as_deref() == Some(want)
        {
            score += 1;
        }
        if let Some(want) = want_worktree
            && let Some(wt) = entry.binding.worktree_path()
            && want.matches(wt)
        {
            score += 1;
        }
        if score > 0 {
            scored.push((score, entry));
        }
    }
    if scored.is_empty() {
        return None;
    }
    let max = scored.iter().map(|(s, _)| *s).max().unwrap_or(0);
    let top: Vec<&ActiveEntry> = scored
        .iter()
        .filter(|(s, _)| *s == max)
        .map(|(_, e)| *e)
        .collect();
    if top.len() == 1 {
        Some(top[0].clone())
    } else {
        // Tie: per plan "Multiple ties → fall through". Caller picks
        // step-4 active-latest instead.
        None
    }
}

/// Step-4 fallback: most-recent `last_used` wins. Each `last_used` is
/// parsed to `jiff::Timestamp` so a hand-edited entry with a TZ offset
/// (which would lex-compare wrong against UTC-Z entries) surfaces as an
/// envelope warning and is treated as ancient (sorts last). Empty
/// `last_used` strings also sort to the bottom.
fn pick_active_latest(entries: &[ActiveEntry], warnings: &mut Vec<String>) -> Option<ActiveEntry> {
    use jiff::Timestamp;

    // Parse each entry's `last_used` once; warn-and-treat-as-ancient on
    // failure (empty string OR bad format). The downstream `max_by` then
    // operates on `Option<Timestamp>` where `None < Some(_)`.
    let parsed: Vec<(Option<Timestamp>, &ActiveEntry)> = entries
        .iter()
        .map(|e| {
            if e.last_used.is_empty() {
                return (None, e);
            }
            match e.last_used.parse::<Timestamp>() {
                Ok(ts) => (Some(ts), e),
                Err(_) => {
                    warnings.push(format!(
                        "active-flow entry `{slug}` has unparseable last_used `{lu}` — treated as ancient",
                        slug = e.slug,
                        lu = e.last_used,
                    ));
                    (None, e)
                }
            }
        })
        .collect();
    parsed
        .into_iter()
        .max_by(|a, b| a.0.cmp(&b.0))
        .map(|(_, e)| e.clone())
}

// ---------------------------------------------------------------------------
// On-disk flow enumeration (mirrors flow::list)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
struct FlowSummary {
    slug: String,
    status: Option<String>,
    branch: Option<String>,
    /// The flow's plan document as `context.toml` spells it — step 1b
    /// compares a `--path` argument against this.
    plan_path: Option<String>,
    /// Raw scope-glob patterns from the flow's `context.toml`. Retained
    /// as the source-of-truth for diagnostics (e.g. logged on a
    /// scope-glob compile failure); the compiled `scope_set` below is
    /// what `any_path_matches_scope` actually consults.
    #[allow(dead_code)]
    scope: Vec<String>,
    /// Pre-compiled scope `GlobSet`, built once during flow
    /// enumeration so repeat `any_path_matches_scope` calls (one per
    /// caller `--path` against each candidate flow) skip the
    /// per-invocation compile loop. `None` when the flow has no
    /// scope or every pattern failed to compile.
    scope_set: Option<GlobSet>,
    /// `updated` rendered as the on-disk display form (`YYYY-MM-DD` for a
    /// TOML date, the raw datetime string otherwise). Lexicographic
    /// comparison is used for "latest" picks, which is correct under
    /// ISO-8601 dates.
    updated: String,
}

impl FlowSummary {
    fn is_complete(&self) -> bool {
        self.status.as_deref() == Some("complete")
    }
}

fn context_path_for(root: &Path, slug: &str) -> PathBuf {
    root.join(".claude")
        .join("flows")
        .join(slug)
        .join("context.toml")
}

fn enumerate_flows(root: &Path) -> Result<Vec<FlowSummary>> {
    let flows_dir = root.join(".claude").join("flows");
    if !flows_dir.exists() {
        return Ok(Vec::new());
    }
    let entries = read_dir_sorted(&flows_dir)?;
    let mut out: Vec<FlowSummary> = Vec::with_capacity(entries.len());
    for entry in entries {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let Some(slug) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        let ctx = path.join("context.toml");
        if !ctx.exists() {
            continue;
        }
        let raw = match std::fs::read_to_string(&ctx) {
            Ok(s) => s,
            // A racing delete or unreadable flow is best-effort skipped here
            // — this enumeration drives candidate filtering, not strict
            // verification (`flow doctor` is the proper invariant check).
            Err(_) => continue,
        };
        let doc: TomlValue = match toml::from_str(&raw) {
            Ok(v) => v,
            Err(_) => continue,
        };
        // Shared `FlowProjection` parse — the same projection
        // `flow::list` consumes. `None` (not a table) is tolerated as
        // "skip this flow": enumeration is best-effort.
        let Some(proj) = FlowProjection::from_toml_value(&doc) else {
            continue;
        };
        // Pre-compile the scope GlobSet once per flow during
        // enumeration. Subsequent `any_path_matches_scope` calls reuse
        // this cached set instead of recompiling per candidate.
        let scope_set = compile_scope_globset(&proj.scope);
        out.push(FlowSummary {
            slug: slug.to_string(),
            status: proj.status,
            branch: proj.branch,
            plan_path: proj.plan_path,
            scope: proj.scope,
            scope_set,
            updated: proj.updated.unwrap_or_default(),
        });
    }
    Ok(out)
}

// ---------------------------------------------------------------------------
// Glob matching (step 2)
// ---------------------------------------------------------------------------

/// One spelling for a `--path` argument and a recorded `plan_path`, so
/// step 1b compares the two forms a caller actually types: repo-relative
/// and `/`-separated. An absolute argument under `root` relativises; one
/// outside it keeps its own spelling and matches nothing.
fn comparable_path(root: &Path, path: &Path) -> String {
    let text = slashed(path);
    let prefix = format!("{}/", slashed(root));
    let relative = text.strip_prefix(&prefix).unwrap_or(&text);
    relative.trim_start_matches("./").to_string()
}

/// `/`-separated, with the `\\?\` prefix off. `root` reaches this module
/// canonicalised, and on Windows that carries a verbatim prefix no argument
/// a caller types ever has — leaving it on makes every strip below miss.
fn slashed(path: &Path) -> String {
    let text = path.to_string_lossy().replace('\\', "/");
    match text.strip_prefix("//?/") {
        Some(rest) => rest.to_string(),
        None => text,
    }
}

/// Compile a `GlobSet` for the flow's scope. Returns `None` when every
/// pattern fails to compile (defensive against hand-edited malformed
/// globs — that case must not crash the resolver). Compile failures on
/// individual patterns are silently dropped.
pub(crate) fn compile_scope_globset(scope: &[String]) -> Option<GlobSet> {
    if scope.is_empty() {
        return None;
    }
    let mut builder = GlobSetBuilder::new();
    let mut any = false;
    for pat in scope {
        if let Ok(g) = Glob::new(pat) {
            builder.add(g);
            any = true;
        }
    }
    if !any {
        return None;
    }
    builder.build().ok()
}

/// True when ANY of the caller's `--path` args matches ANY of `scope`'s
/// globs. Used by the unit tests; production resolve consumes the cached
/// `FlowSummary::scope_set` directly.
#[cfg(test)]
fn any_path_matches_scope(paths: &[PathBuf], scope: &[String]) -> bool {
    let Some(set) = compile_scope_globset(scope) else {
        return false;
    };
    paths.iter().any(|p| set.is_match(p))
}

// ---------------------------------------------------------------------------
// Staleness annotation (mirrors flow::stale)
// ---------------------------------------------------------------------------

/// Compute `{stale, age_seconds, reason}` for the resolved flow, given its
/// context.toml table. Mirrors the simple-date arithmetic in
/// `flow::stale::verdict_from_iso_string`. The threshold is hardcoded to
/// 7 days — `flow resolve --with-staleness` doesn't expose a custom
/// threshold (the caller can call `flow stale --threshold` directly for
/// that, per Phase A leaf separation). Returns JSON `null` semantics in
/// JSON form when `updated` is missing/unparseable.
fn compute_staleness(table: &toml::map::Map<String, TomlValue>) -> JsonValue {
    let updated = table.get("updated");
    let iso: String = match updated {
        Some(TomlValue::Datetime(dt)) => dt.to_string(),
        Some(TomlValue::String(s)) => s.clone(),
        _ => {
            return json!({
                "stale": true,
                "age_seconds": JsonValue::Null,
                "reason": "updated field missing",
            });
        }
    };

    // Parse + today resolution route through `crate::time` so tests can
    // pin the clock through its injection seam, and the error messages
    // stay in lock-step with `stale.rs`.
    let updated_date = match parse_iso_to_date(&iso) {
        Ok(d) => d,
        Err(_) => {
            return json!({
                "stale": true,
                "age_seconds": JsonValue::Null,
                "reason": "updated field unparseable",
            });
        }
    };
    let today = match today_utc_date() {
        Ok(d) => d,
        Err(_) => {
            return json!({
                "stale": true,
                "age_seconds": JsonValue::Null,
                "reason": "could not resolve today's UTC date",
            });
        }
    };

    let age_days = crate::time::age_days(updated_date, today);
    let age_seconds: u64 = age_days.saturating_mul(86_400);
    let threshold = Duration::from_secs(7 * 86_400);
    let stale = Duration::from_secs(age_seconds) > threshold;
    let reason = if stale {
        "updated > 7d ago".to_string()
    } else {
        "updated within threshold".to_string()
    };
    json!({
        "stale": stale,
        "age_seconds": age_seconds,
        "reason": reason,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_artifacts_yields_five_canonical_paths() {
        let a = CanonicalArtifacts::for_slug("feature-x");
        assert_eq!(
            a.review_ledger,
            ".claude/flows/feature-x/review-ledger.toml"
        );
        assert_eq!(
            a.optimise_findings,
            ".claude/flows/feature-x/optimise-findings.toml"
        );
        assert_eq!(
            a.execution_record,
            ".claude/flows/feature-x/execution-record.toml"
        );
        assert_eq!(
            a.plan_review_findings,
            ".claude/flows/feature-x/plan-review-findings.toml"
        );
        assert_eq!(a.tasks, ".claude/flows/feature-x/tasks.toml");
    }

    #[test]
    fn glob_matcher_smoke() {
        let scope = vec!["src/foo/**".to_string()];
        assert!(any_path_matches_scope(
            &[PathBuf::from("src/foo/bar.rs")],
            &scope
        ));
        assert!(!any_path_matches_scope(
            &[PathBuf::from("src/baz/bar.rs")],
            &scope
        ));
    }

    #[test]
    fn glob_matcher_handles_malformed_patterns_as_non_match() {
        // A truly-malformed glob (unbalanced bracket) shouldn't panic and
        // shouldn't accidentally match.
        let scope = vec!["[unbalanced".to_string()];
        assert!(!any_path_matches_scope(
            &[PathBuf::from("src/foo/bar.rs")],
            &scope
        ));
    }

    use crate::flow::schema::Binding;

    #[test]
    fn best_binding_match_returns_unique_top_score() {
        let entries = vec![
            ActiveEntry {
                slug: "a".to_string(),
                last_used: "2026-05-08T00:00:00Z".to_string(),
                binding: Binding {
                    branch: Some("feat/x".to_string()),
                    ..Default::default()
                },
            },
            ActiveEntry {
                slug: "b".to_string(),
                last_used: "2026-05-09T00:00:00Z".to_string(),
                binding: Binding {
                    branch: Some("feat/y".to_string()),
                    ..Default::default()
                },
            },
        ];
        let best = best_binding_match(&entries, Some("feat/y"), None);
        assert!(best.is_some());
        assert_eq!(best.unwrap().slug, "b");
    }

    #[test]
    fn best_binding_match_falls_through_on_tie() {
        let entries = vec![
            ActiveEntry {
                slug: "a".to_string(),
                last_used: "2026-05-08T00:00:00Z".to_string(),
                binding: Binding {
                    branch: Some("feat/x".to_string()),
                    ..Default::default()
                },
            },
            ActiveEntry {
                slug: "b".to_string(),
                last_used: "2026-05-09T00:00:00Z".to_string(),
                binding: Binding {
                    branch: Some("feat/x".to_string()),
                    ..Default::default()
                },
            },
        ];
        let best = best_binding_match(&entries, Some("feat/x"), None);
        assert!(best.is_none(), "tie at top score must fall through");
    }

    const SLUG: &str = "alpha";

    /// Record `plan_path` for [`SLUG`] in a sandbox `context.toml`. An empty
    /// value records the key as absent, which is what a flow predating the
    /// field carries.
    fn seed_context(root: &Path, plan_path: &str) {
        let dir = root.join(".claude").join("flows").join(SLUG);
        std::fs::create_dir_all(&dir).unwrap();
        let recorded = if plan_path.is_empty() {
            String::new()
        } else {
            format!("plan_path = '{plan_path}'\n")
        };
        std::fs::write(
            dir.join("context.toml"),
            format!("schema_version = 1\nslug = \"{SLUG}\"\n{recorded}"),
        )
        .unwrap();
    }

    /// Seed the context AND write the plan document it names, repo-relative.
    fn seed_plan(root: &Path, body: &str) {
        seed_context(root, "docs/plans/p.md");
        let plans = root.join("docs").join("plans");
        std::fs::create_dir_all(&plans).unwrap();
        std::fs::write(plans.join("p.md"), body).unwrap();
    }

    #[test]
    fn a_plan_with_a_tasks_section_expects_a_store() {
        crate::test_support::with_root(|root| {
            seed_plan(root, "# Plan\n\n## Tasks\n\n### 1. Do it\n");
            assert!(plan_declares_tasks(SLUG));
        });
    }

    #[test]
    fn a_plan_without_one_and_an_absent_plan_both_stay_quiet() {
        crate::test_support::with_root(|root| {
            seed_plan(root, "# Plan\n\n## Approach\n\nprose\n");
            assert!(!plan_declares_tasks(SLUG));

            seed_context(root, "docs/plans/gone.md");
            assert!(!plan_declares_tasks(SLUG));

            seed_context(root, "");
            assert!(!plan_declares_tasks(SLUG));

            assert!(!plan_declares_tasks("no-such-flow"));
        });
    }

    #[test]
    fn a_fenced_tasks_heading_is_not_a_tasks_section() {
        crate::test_support::with_root(|root| {
            seed_plan(root, "# Plan\n\n```md\n## Tasks\n```\n\n## Risks\n");
            assert!(!plan_declares_tasks(SLUG));
        });
    }

    /// The width-tracking the shared `tasks::markdown` fence scanner brings:
    /// a three-backtick line inside a four-backtick fence does not close it.
    #[test]
    fn a_wider_fence_survives_an_inner_marker() {
        crate::test_support::with_root(|root| {
            seed_plan(root, "# Plan\n\n````md\n```\n## Tasks\n````\n");
            assert!(!plan_declares_tasks(SLUG));
        });
    }

    /// The existence-oracle case. The outside document really does hold a
    /// `## Tasks` heading, so a `true` here could only come from reading it.
    #[test]
    fn an_absolute_plan_path_outside_the_repo_is_not_read() {
        let outside = tempfile::tempdir().unwrap();
        let target = outside.path().join("secret.md");
        std::fs::write(&target, "# not yours\n\n## Tasks\n\n### 1. Do it\n").unwrap();

        crate::test_support::with_root(|root| {
            seed_context(root, &target.display().to_string());
            assert!(!plan_declares_tasks(SLUG));
        });
    }

    /// The non-`.md` value the seam refuses alongside the escaping ones. The
    /// document is contained and holds a `## Tasks` heading, so the refusal is
    /// the only thing that can produce `false`. (The traversal spelling needs
    /// a real file outside the sandbox root, so it is pinned in
    /// `tests/flow_path_seam.rs`, where the root can be nested inside a
    /// temporary directory the test owns.)
    #[test]
    fn a_non_markdown_plan_path_is_not_read() {
        crate::test_support::with_root(|root| {
            seed_context(root, "docs/plans/p.txt");
            let plans = root.join("docs").join("plans");
            std::fs::create_dir_all(&plans).unwrap();
            std::fs::write(plans.join("p.txt"), "# Plan\n\n## Tasks\n").unwrap();
            assert!(!plan_declares_tasks(SLUG));
        });
    }

    #[test]
    fn a_path_arg_and_a_recorded_plan_path_reach_one_spelling() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let want = "docs/plans/p.md";
        assert_eq!(comparable_path(root, Path::new(want)), want);
        assert_eq!(comparable_path(root, Path::new("./docs/plans/p.md")), want);
        assert_eq!(comparable_path(root, Path::new("docs\\plans\\p.md")), want);
        assert_eq!(
            comparable_path(root, &root.join("docs").join("plans").join("p.md")),
            want
        );
    }

    #[test]
    fn pick_active_latest_picks_highest_last_used() {
        let entries = vec![
            ActiveEntry {
                slug: "a".to_string(),
                last_used: "2026-05-08T00:00:00Z".to_string(),
                binding: Binding::default(),
            },
            ActiveEntry {
                slug: "b".to_string(),
                last_used: "2026-05-09T00:00:00Z".to_string(),
                binding: Binding::default(),
            },
        ];
        let latest = pick_active_latest(&entries, &mut Vec::new());
        assert_eq!(latest.unwrap().slug, "b");
    }
}
