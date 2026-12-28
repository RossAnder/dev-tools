//! Promotion targets — what a `promoted_to` value or a `triage --to`
//! argument names.
//!
//! A value resolves to an `external:` reference, a flow by slug, or
//! `Unknown`. Resolution never errors on a value, so a caller walking many
//! rows reports a reason per row instead of aborting on one.

use std::collections::BTreeMap;
use std::path::Path;

use anyhow::Result;

use crate::flow::schema::STATUS_COMPLETE;
use crate::flow::{FlowProjection, validate_slug};
use crate::io::{advise, read_dir_sorted, read_toml_reason, relativise};
use crate::layout;

const EXTERNAL_PREFIX: &str = "external:";

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Target {
    Flow {
        slug: String,
        /// Empty when the flow's `context.toml` carries no `status`.
        status: String,
    },
    /// The text after the `external:` prefix.
    External(String),
    Unknown(String),
}

impl Target {
    /// A flow at `complete`, which no new work will reach.
    pub(crate) fn is_closed(&self) -> bool {
        matches!(self, Target::Flow { status, .. } if status == STATUS_COMPLETE)
    }

    pub(crate) fn stored_value(&self) -> String {
        match self {
            Target::Flow { slug, .. } => slug.clone(),
            Target::External(text) => format!("{EXTERNAL_PREFIX}{text}"),
            Target::Unknown(raw) => raw.clone(),
        }
    }
}

/// A `context.toml` left out of the index, shaped as `flow list` reports it
/// under `skipped`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SkippedFlow {
    /// Relative to the repo root, `/`-separated.
    pub(crate) path: String,
    pub(crate) reason: String,
}

impl SkippedFlow {
    pub(crate) fn to_json(&self) -> serde_json::Value {
        serde_json::json!({"path": self.path, "reason": self.reason})
    }
}

/// An index over `.claude/flows/*/context.toml`, built once per command.
#[derive(Debug)]
pub(crate) struct Resolver {
    /// Each flow's `status`, empty when its `context.toml` carries none.
    flows: BTreeMap<String, String>,
    skipped: Vec<SkippedFlow>,
}

impl Resolver {
    /// A flow whose `context.toml` cannot be read or parsed is left out of
    /// the index rather than failing the build, and recorded in `skipped`.
    pub(crate) fn new(root: &Path) -> Result<Resolver> {
        let mut resolver = Resolver {
            flows: BTreeMap::new(),
            skipped: Vec::new(),
        };
        let flows_dir = layout::flows_dir(root);
        if !flows_dir.exists() {
            return Ok(resolver);
        }
        for entry in read_dir_sorted(&flows_dir)? {
            let path = entry.path();
            let Some(slug) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            if validate_slug(slug).is_err() {
                continue;
            }
            let ctx = path.join(layout::CONTEXT_FILE);
            if !ctx.is_file() {
                continue;
            }
            let doc = match read_toml_reason(&ctx) {
                Ok(doc) => doc,
                Err(reason) => {
                    resolver.skipped.push(SkippedFlow {
                        path: relativise(root, &ctx),
                        reason,
                    });
                    continue;
                }
            };
            let Some(proj) = FlowProjection::from_toml_value(&doc) else {
                continue;
            };
            resolver
                .flows
                .insert(slug.to_string(), proj.status.unwrap_or_default());
        }
        Ok(resolver)
    }

    /// In enumeration order, so a report built from it is stable run to run.
    pub(crate) fn skipped(&self) -> &[SkippedFlow] {
        &self.skipped
    }

    /// For a caller whose envelope has no slot for [`Resolver::skipped`].
    pub(crate) fn advise_skipped(&self) {
        for skip in &self.skipped {
            advise!("tomlctl: warning: skipped {}: {}", skip.path, skip.reason);
        }
    }

    pub(crate) fn resolve(&self, raw: &str) -> Target {
        if let Some(text) = raw.strip_prefix(EXTERNAL_PREFIX) {
            return Target::External(text.to_string());
        }
        if validate_slug(raw).is_ok()
            && let Some(status) = self.flows.get(raw)
        {
            return Target::Flow {
                slug: raw.to_string(),
                status: status.clone(),
            };
        }
        Target::Unknown(raw.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{with_root, write};

    fn seed_flow(root: &Path, slug: &str, status: &str) {
        write(
            root,
            &format!(".claude/flows/{slug}/context.toml"),
            format!("status = \"{status}\"\n").as_bytes(),
        );
    }

    fn resolve(root: &Path, raw: &str) -> Target {
        Resolver::new(root).unwrap().resolve(raw)
    }

    #[test]
    fn slug_resolves_to_its_flow() {
        with_root(|root| {
            seed_flow(root, "alpha", "in-progress");
            let target = resolve(root, "alpha");
            assert_eq!(
                target,
                Target::Flow {
                    slug: "alpha".into(),
                    status: "in-progress".into(),
                }
            );
            assert_eq!(target.stored_value(), "alpha");
            assert!(!target.is_closed());
        });
    }

    #[test]
    fn a_plan_path_resolves_to_unknown_even_when_a_flow_binds_it() {
        with_root(|root| {
            write(
                root,
                ".claude/flows/alpha/context.toml",
                b"status = \"draft\"\nplan_path = \"docs/plans/alpha.md\"\n",
            );
            write(root, "docs/plans/alpha.md", b"# Plan\n");
            write(root, "docs/plans/loose.md", b"# Plan\n");
            for raw in [
                "docs/plans/alpha.md",
                "./docs/plans/alpha.md",
                "docs/plans/loose.md",
            ] {
                let target = resolve(root, raw);
                assert_eq!(target, Target::Unknown(raw.into()), "{raw}");
                assert_eq!(target.stored_value(), raw);
            }
        });
    }

    #[test]
    fn external_prefix_resolves_to_external() {
        with_root(|root| {
            seed_flow(root, "alpha", "draft");
            let target = resolve(root, "external:alpha");
            assert_eq!(target, Target::External("alpha".into()));
            assert_eq!(target.stored_value(), "external:alpha");
        });
    }

    #[test]
    fn unknown_values_resolve_to_unknown() {
        with_root(|root| {
            for raw in ["task-store-polish", "../alpha", "/etc/alpha"] {
                let target = resolve(root, raw);
                assert_eq!(target, Target::Unknown(raw.into()));
                assert_eq!(target.stored_value(), raw);
            }
        });
    }

    #[test]
    fn flows_at_complete_are_closed() {
        with_root(|root| {
            seed_flow(root, "done", "complete");
            seed_flow(root, "live", "in-progress");
            assert!(resolve(root, "done").is_closed());
            assert!(!resolve(root, "live").is_closed());
        });
    }

    #[test]
    fn malformed_context_is_skipped_without_failing_the_build() {
        with_root(|root| {
            write(
                root,
                ".claude/flows/broken/context.toml",
                b"status = [unclosed\n",
            );
            seed_flow(root, "alpha", "draft");
            let resolver = Resolver::new(root).expect("a malformed flow must not fail the build");
            assert_eq!(resolver.resolve("broken"), Target::Unknown("broken".into()));
            assert!(matches!(resolver.resolve("alpha"), Target::Flow { .. }));
            let skipped = resolver.skipped();
            assert_eq!(skipped.len(), 1, "{skipped:?}");
            assert_eq!(skipped[0].path, ".claude/flows/broken/context.toml");
            assert!(
                skipped[0].reason.starts_with("TOML parse error at line 1"),
                "{skipped:?}"
            );
        });
    }

    #[test]
    fn missing_flows_dir_gives_an_empty_index() {
        with_root(|root| {
            let resolver = Resolver::new(root).unwrap();
            assert_eq!(resolver.resolve("alpha"), Target::Unknown("alpha".into()));
        });
    }
}
