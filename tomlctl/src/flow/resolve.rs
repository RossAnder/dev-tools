//! `tomlctl flow resolve` — pick the flow a command binds.
//!
//! Read-only. Steps, first hit wins:
//! 1. `--flow <slug>` → `explicit-flag` when its `context.toml` exists, a
//!    `kind=not_found` error otherwise; never falls through.
//! 2. `--path` against each flow's `scope` globs → `scope-glob` on a unique
//!    hit, an unresolved tie otherwise.
//! 3. `--branch` against each registry entry's binding → `active-binding`.
//! 4. The registry entry with the latest `last_used` → `active-latest`.
//! 5. `--branch` against each flow's `context.toml` → `branch-match`.
//! 6. `none`, with `resolved: false`.
//!
//! Every step but the first skips a `complete` flow.
//!
//! Honours `--verify-integrity` on the active-flow registry and on the
//! resolved `context.toml`.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use globset::{Glob, GlobSet, GlobSetBuilder};
use serde_json::Value as JsonValue;
use toml::Value as TomlValue;

use crate::cli::{ReadIntegrityArgs, read_integrity_opts};
use crate::errors::{ErrorKind, tagged_err};
use crate::flow::active::active_flow_path;
use crate::flow::schema::{ActiveDoc, ActiveEntry, FlowProjection, STATUS_COMPLETE};
use crate::integrity::{IntegrityOpts, maybe_verify_integrity};
use crate::io::{read_dir_sorted, read_toml, relativise, repo_or_cwd_root, with_shared_lock};
use crate::layout::{CONTEXT_FILE, flow_dir, flows_dir};
use crate::output::print_json_line;

/// The envelope's `source` field; `as_str` is the wire string.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ResolveSource {
    ExplicitFlag,
    ScopeGlob,
    ActiveBinding,
    ActiveLatest,
    BranchMatch,
    None,
}

impl ResolveSource {
    fn as_str(self) -> &'static str {
        match self {
            ResolveSource::ExplicitFlag => "explicit-flag",
            ResolveSource::ScopeGlob => "scope-glob",
            ResolveSource::ActiveBinding => "active-binding",
            ResolveSource::ActiveLatest => "active-latest",
            ResolveSource::BranchMatch => "branch-match",
            ResolveSource::None => "none",
        }
    }
}

pub(crate) fn dispatch(
    flow: Option<String>,
    path: Vec<PathBuf>,
    branch: Option<String>,
    integrity: ReadIntegrityArgs,
) -> Result<()> {
    let root = repo_or_cwd_root()?;
    let opts = read_integrity_opts(&integrity);
    let envelope = resolve(&root, flow.as_deref(), &path, branch.as_deref(), opts)?;
    print_json_line(&envelope)
}

fn resolve(
    root: &Path,
    flow: Option<&str>,
    paths: &[PathBuf],
    branch: Option<&str>,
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
                opts,
                &warnings,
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

    let flows = enumerate_flows(root)?;

    // Step 2: scope-glob match.
    if !paths.is_empty() {
        let candidates: Vec<&FlowSummary> = flows
            .iter()
            .filter(|f| !f.is_complete())
            .filter(|f| match &f.scope_set {
                Some(set) => paths.iter().any(|p| set.is_match(p)),
                None => false,
            })
            .collect();
        match candidates.len() {
            0 => {}
            1 => {
                let slug = candidates[0].slug.clone();
                return build_resolved_envelope(
                    root,
                    &slug,
                    ResolveSource::ScopeGlob,
                    false,
                    Vec::new(),
                    opts,
                    &warnings,
                );
            }
            _ => {
                // A tie is not a resolution: the caller presents the
                // candidates to the user.
                let tie: Vec<String> = candidates.iter().map(|f| f.slug.clone()).collect();
                return build_unresolved_envelope_with_ties(
                    ResolveSource::ScopeGlob,
                    tie,
                    warnings,
                );
            }
        }
    }

    // Steps 3 and 4: the registry.
    let registry_path = active_flow_path(root);
    let registry_entries = if registry_path.exists() {
        // The verify and the read share one shared lock so they observe a
        // single (TOML, sidecar) pair.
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
        // Step 3: binding match.
        match branch {
            None => warnings.push("step-3 binding-match skipped: no --branch provided".to_string()),
            Some(want) => {
                if let Some(best) = unique_branch_binding(&registry_entries, want) {
                    let ctx = context_path_for(root, &best.slug);
                    if ctx.exists() {
                        return build_resolved_envelope(
                            root,
                            &best.slug,
                            ResolveSource::ActiveBinding,
                            false,
                            Vec::new(),
                            opts,
                            &warnings,
                        );
                    }
                    warnings.push(format!(
                        "active-binding match {slug} has no context.toml at {path}; falling through",
                        slug = best.slug,
                        path = relativise(root, &ctx)
                    ));
                }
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
                    opts,
                    &warnings,
                );
            }
            warnings.push(format!(
                "active-latest candidate {slug} has no context.toml at {path}; falling through",
                slug = latest.slug,
                path = relativise(root, &ctx)
            ));
        }
    }

    // Step 5: branch-match against each flow's own `branch`.
    if let Some(want_branch) = branch {
        let mut branch_hits: Vec<&FlowSummary> = flows
            .iter()
            .filter(|f| !f.is_complete())
            .filter(|f| f.branch.as_deref() == Some(want_branch))
            .collect();
        if !branch_hits.is_empty() {
            // Newest `updated` first.
            branch_hits.sort_by(|a, b| b.updated.cmp(&a.updated));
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
                opts,
                &warnings,
            );
        }
    }

    // Step 6: none.
    warnings.push("no flow resolves; user prompt required".to_string());
    Ok(ResolveEnvelope::unresolved(ResolveSource::None, Vec::new(), warnings).to_json())
}

/// The output envelope. Its field order is the wire order. An unresolved
/// envelope carries only `resolved`, `source`, `ties_broken`,
/// `tie_candidates` and `warnings`.
struct ResolveEnvelope {
    resolved: bool,
    slug: Option<String>,
    source: ResolveSource,
    ties_broken: bool,
    tie_candidates: Vec<String>,
    context_path: Option<String>,
    scope: Option<Vec<String>>,
    branch: Option<String>,
    status: Option<String>,
    warnings: Vec<String>,
}

impl ResolveEnvelope {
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
            scope: None,
            branch: None,
            status: None,
            warnings,
        }
    }

    #[allow(clippy::wrong_self_convention)]
    fn to_json(self) -> JsonValue {
        let mut obj = serde_json::Map::new();
        obj.insert("resolved".to_string(), JsonValue::Bool(self.resolved));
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
        }
        let warnings_json: Vec<JsonValue> =
            self.warnings.into_iter().map(JsonValue::String).collect();
        obj.insert("warnings".to_string(), JsonValue::Array(warnings_json));
        JsonValue::Object(obj)
    }
}

/// The resolved envelope, projected from the flow's `context.toml`.
fn build_resolved_envelope(
    root: &Path,
    slug: &str,
    source: ResolveSource,
    ties_broken: bool,
    tie_candidates: Vec<String>,
    opts: IntegrityOpts,
    warnings: &[String],
) -> Result<JsonValue> {
    let context_path = context_path_for(root, slug);

    // The verify and the read share one shared lock.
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

    let text = |key: &str| table.get(key).and_then(|v| v.as_str()).map(str::to_string);
    let scope: Vec<String> = table
        .get("scope")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default();

    let envelope = ResolveEnvelope {
        resolved: true,
        slug: Some(slug.to_string()),
        source,
        ties_broken,
        tie_candidates,
        context_path: Some(relativise(root, &context_path)),
        scope: Some(scope),
        branch: text("branch"),
        status: text("status"),
        warnings: warnings.to_vec(),
    };
    Ok(envelope.to_json())
}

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

fn load_active_entries(file: &Path, warnings: &mut Vec<String>) -> Result<Vec<ActiveEntry>> {
    // A malformed registry yields no entries, with a breadcrumb, so resolve
    // falls through to step 5 instead of failing on a corrupt file.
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

/// The one registry entry whose binding names `want` as its branch. `None`
/// when no entry does or several do, so the caller falls through to step 4.
fn unique_branch_binding(entries: &[ActiveEntry], want: &str) -> Option<ActiveEntry> {
    let mut hits = entries
        .iter()
        .filter(|entry| entry.binding.branch.as_deref() == Some(want));
    let first = hits.next()?;
    hits.next().is_none().then(|| first.clone())
}

/// Step 4: the most recent `last_used` wins. Each is parsed as a timestamp,
/// so a hand-edited offset cannot lex-compare wrong against `Z` entries; an
/// empty or unparseable one sorts last, and the latter warns.
fn pick_active_latest(entries: &[ActiveEntry], warnings: &mut Vec<String>) -> Option<ActiveEntry> {
    use jiff::Timestamp;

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

#[derive(Debug, Clone)]
struct FlowSummary {
    slug: String,
    status: Option<String>,
    branch: Option<String>,
    /// The flow's `scope` globs compiled once; `None` when it has none or
    /// none compiles.
    scope_set: Option<GlobSet>,
    /// `updated` in its on-disk display form; ISO dates order lexically.
    updated: String,
}

impl FlowSummary {
    fn is_complete(&self) -> bool {
        self.status.as_deref() == Some(STATUS_COMPLETE)
    }
}

fn context_path_for(root: &Path, slug: &str) -> PathBuf {
    flow_dir(root, slug).join(CONTEXT_FILE)
}

fn enumerate_flows(root: &Path) -> Result<Vec<FlowSummary>> {
    let flows_dir = flows_dir(root);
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
        let ctx = path.join(CONTEXT_FILE);
        // Enumeration is best-effort: a flow that vanished, cannot be read or
        // does not parse is skipped here; `flow doctor` reports it.
        let Ok(raw) = std::fs::read_to_string(&ctx) else {
            continue;
        };
        let Ok(doc) = toml::from_str::<TomlValue>(&raw) else {
            continue;
        };
        let Some(proj) = FlowProjection::from_toml_value(&doc) else {
            continue;
        };
        out.push(FlowSummary {
            slug: slug.to_string(),
            status: proj.status,
            branch: proj.branch,
            scope_set: compile_scope_globset(&proj.scope),
            updated: proj.updated.unwrap_or_default(),
        });
    }
    Ok(out)
}

/// `None` when no pattern compiles; a malformed glob is dropped rather than
/// failing the resolver.
fn compile_scope_globset(scope: &[String]) -> Option<GlobSet> {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flow::schema::Binding;

    fn matches(paths: &[&str], scope: &[&str]) -> bool {
        let scope: Vec<String> = scope.iter().map(|s| s.to_string()).collect();
        compile_scope_globset(&scope).is_some_and(|set| paths.iter().any(|p| set.is_match(p)))
    }

    #[test]
    fn glob_matcher_smoke() {
        assert!(matches(&["src/foo/bar.rs"], &["src/foo/**"]));
        assert!(!matches(&["src/baz/bar.rs"], &["src/foo/**"]));
    }

    #[test]
    fn glob_matcher_handles_malformed_patterns_as_non_match() {
        assert!(!matches(&["src/foo/bar.rs"], &["[unbalanced"]));
    }

    fn entry(slug: &str, last_used: &str, branch: Option<&str>) -> ActiveEntry {
        ActiveEntry {
            slug: slug.to_string(),
            last_used: last_used.to_string(),
            binding: Binding {
                branch: branch.map(str::to_string),
                ..Default::default()
            },
        }
    }

    #[test]
    fn a_unique_branch_binding_wins() {
        let entries = vec![
            entry("a", "2026-05-08T00:00:00Z", Some("feat/x")),
            entry("b", "2026-05-09T00:00:00Z", Some("feat/y")),
        ];
        let best = unique_branch_binding(&entries, "feat/y");
        assert_eq!(best.map(|e| e.slug).as_deref(), Some("b"));
    }

    #[test]
    fn a_shared_branch_binding_falls_through() {
        let entries = vec![
            entry("a", "2026-05-08T00:00:00Z", Some("feat/x")),
            entry("b", "2026-05-09T00:00:00Z", Some("feat/x")),
        ];
        assert!(unique_branch_binding(&entries, "feat/x").is_none());
    }

    #[test]
    fn pick_active_latest_picks_highest_last_used() {
        let entries = vec![
            entry("a", "2026-05-08T00:00:00Z", None),
            entry("b", "2026-05-09T00:00:00Z", None),
        ];
        let latest = pick_active_latest(&entries, &mut Vec::new());
        assert_eq!(latest.unwrap().slug, "b");
    }
}
