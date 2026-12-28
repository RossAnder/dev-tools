//! The one rule for which task owns a path, and the names of a flow's own
//! directories.
//!
//! A `files` entry owns the path equal to it and every path beneath it on a
//! `/` boundary, with or without a trailing slash, so a folder entry needs no
//! marker. The module is pure: no git and no file system.

#![allow(dead_code)]

use std::collections::{BTreeMap, BTreeSet};

use crate::generated::canonical_path;
use crate::integrity::SIDECAR_SUFFIX;
use crate::io::absolute_anywhere;
use crate::layout::{DOCS_FLOWS_DIR, FLOWS_DIR, REPO_STORES, REVIEW_STORE_FILE};

/// Why `path` can name no file of the repo, to follow the path in a message,
/// or `None` when it can: it is absolute, is a URL or has a `..` segment.
pub(crate) fn escapes(path: &str) -> Option<&'static str> {
    let path = canonical_path(path);
    if absolute_anywhere(&path) {
        return Some("is absolute");
    }
    if path
        .split_once('/')
        .is_some_and(|(first, _)| first.ends_with(':'))
    {
        return Some("is a URL");
    }
    path.split('/')
        .any(|segment| segment == "..")
        .then_some("has a `..` segment")
}

/// Whether `entry` owns `path`: their canonical forms are equal, or the path's
/// starts with the entry's followed by `/`. An empty entry owns nothing.
pub(crate) fn owns(entry: &str, path: &str) -> bool {
    let entry = canonical_path(entry);
    if entry.is_empty() {
        return false;
    }
    let path = canonical_path(path);
    path == entry
        || path
            .strip_prefix(entry.as_str())
            .is_some_and(|rest| rest.starts_with('/'))
}

/// `owns` after folding the letter case of both sides.
pub(crate) fn owns_folded(entry: &str, path: &str) -> bool {
    owns(&entry.to_lowercase(), &path.to_lowercase())
}

/// Whether either entry owns the other, for disjointness between rows.
pub(crate) fn overlaps(a: &str, b: &str) -> bool {
    owns(a, b) || owns(b, a)
}

/// `overlaps` after folding the letter case of both sides.
pub(crate) fn overlaps_folded(a: &str, b: &str) -> bool {
    overlaps(&a.to_lowercase(), &b.to_lowercase())
}

/// The entries of the rows of a milestone, plus exact-only paths that own no
/// children.
#[derive(Debug, Default, Clone)]
pub(crate) struct Claims {
    entries: Vec<(u32, String)>,
    exact: BTreeSet<String>,
}

impl Claims {
    pub(crate) fn new<I, E, S>(entries: I, exact: E) -> Self
    where
        I: IntoIterator<Item = (u32, String)>,
        E: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        Claims {
            entries: entries.into_iter().collect(),
            exact: exact
                .into_iter()
                .map(|path| canonical_path(path.as_ref()))
                .collect(),
        }
    }

    /// Whether any row entry owns `path`, or it is an exact-only path.
    pub(crate) fn holds(&self, path: &str) -> bool {
        self.exact.contains(&canonical_path(path))
            || self.entries.iter().any(|(_, entry)| owns(entry, path))
    }

    /// The rows owning `path`, ascending and deduplicated.
    pub(crate) fn holders(&self, path: &str) -> Vec<u32> {
        let ids: BTreeSet<u32> = self
            .entries
            .iter()
            .filter(|(_, entry)| owns(entry, path))
            .map(|(id, _)| *id)
            .collect();
        ids.into_iter().collect()
    }

    /// The row entries that own at least one of `paths`.
    pub(crate) fn hit_entries<'a, I>(&self, paths: I) -> BTreeSet<String>
    where
        I: IntoIterator<Item = &'a String>,
    {
        let paths: Vec<&String> = paths.into_iter().collect();
        self.entries
            .iter()
            .filter(|(_, entry)| paths.iter().any(|path| owns(entry, path)))
            .map(|(_, entry)| entry.clone())
            .collect()
    }

    /// Row entries grouped by the row that holds them.
    #[allow(dead_code)]
    pub(crate) fn by_row(&self) -> BTreeMap<u32, Vec<String>> {
        let mut map: BTreeMap<u32, Vec<String>> = BTreeMap::new();
        for (id, entry) in &self.entries {
            map.entry(*id).or_default().push(entry.clone());
        }
        map
    }
}

/// A flow's own directories and exempt store paths.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FlowPaths {
    pub(crate) store_dir: String,
    pub(crate) docs_dir: String,
    pub(crate) run_notes_dir: String,
    /// `layout::REPO_STORES` and the flow's review store, each with its sidecar.
    pub(crate) exempt_stores: Vec<String>,
}

impl FlowPaths {
    pub(crate) fn new(slug: &str) -> Self {
        let store_dir = format!("{FLOWS_DIR}/{slug}/");
        let docs_dir = format!("{DOCS_FLOWS_DIR}/{slug}/");
        let mut exempt_stores = Vec::new();
        let review = format!("{store_dir}{REVIEW_STORE_FILE}");
        for store in REPO_STORES.into_iter().map(str::to_string).chain([review]) {
            exempt_stores.push(format!("{store}{SIDECAR_SUFFIX}"));
            exempt_stores.push(store);
        }
        FlowPaths {
            run_notes_dir: format!("{docs_dir}notes/run/"),
            store_dir,
            docs_dir,
            exempt_stores,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folder_entry_owns_beneath_with_or_without_slash() {
        for entry in ["packages", "packages/", "./packages", ".\\packages\\"] {
            assert!(owns(entry, "packages/a/b.ts"), "{entry}");
            assert!(owns(entry, "packages"), "{entry}");
        }
        assert!(!owns("packages", "packagesX/a.ts"));
        assert!(!owns("packages", "other/packages/a.ts"));
    }

    #[test]
    fn a_path_outside_the_repo_escapes_with_its_reason() {
        for (path, reason) in [
            ("https://x.test/y.md", Some("is a URL")),
            ("file:///etc/passwd", Some("is a URL")),
            ("C:/x", Some("is absolute")),
            ("/etc/x", Some("is absolute")),
            ("a/../b", Some("has a `..` segment")),
            ("ab:c/x", None),
            ("src/a:/b", None),
            ("src/a.rs", None),
        ] {
            assert_eq!(escapes(path), reason, "{path}");
        }
    }

    #[test]
    fn file_entry_owns_only_itself() {
        assert!(owns("src/a.rs", "src/a.rs"));
        assert!(owns("src/a.rs", "./src//a.rs"));
        assert!(!owns("src/a.rs", "src/a.rs.bak"));
        assert!(!owns("src/a.rs", "src"));
    }

    #[test]
    fn empty_entry_owns_nothing() {
        assert!(!owns("", "a.rs"));
        assert!(!owns("./", "a.rs"));
        assert!(!owns("", ""));
    }

    #[test]
    fn folded_matches_across_case() {
        assert!(!owns("Src", "src/a.rs"));
        assert!(owns_folded("Src", "src/A.rs"));
        assert!(!owns_folded("Src", "srcx/a.rs"));
    }

    #[test]
    fn overlaps_both_directions() {
        assert!(overlaps("src", "src/a.rs"));
        assert!(overlaps("src/a.rs", "src/"));
        assert!(!overlaps("src/a.rs", "src/b.rs"));
        assert!(!overlaps("", "src"));
        assert!(!overlaps("Src", "src/a.rs"));
        assert!(overlaps_folded("Src", "src/A.rs"));
        assert!(overlaps_folded("src/A.rs", "Src"));
    }

    #[test]
    fn holders_ascending_and_deduplicated() {
        let claims = Claims::new(
            [
                (5, "src".to_string()),
                (2, "src/a.rs".to_string()),
                (5, "src/a.rs".to_string()),
                (9, "docs".to_string()),
            ],
            Vec::<String>::new(),
        );
        assert_eq!(claims.holders("src/a.rs"), vec![2, 5]);
        assert!(claims.holders("none").is_empty());
        assert!(claims.holds("src/a.rs"));
        assert!(!claims.holds("lib/a.rs"));
        let hit = claims.hit_entries(&["src/a.rs".to_string()]);
        assert_eq!(
            hit.into_iter().collect::<Vec<_>>(),
            vec!["src".to_string(), "src/a.rs".to_string()]
        );
    }

    #[test]
    fn exact_store_paths_own_no_children() {
        let claims = Claims::new(Vec::<(u32, String)>::new(), [".claude/backlog.toml"]);
        assert!(claims.holds(".claude/backlog.toml"));
        assert!(claims.holds("./.claude/backlog.toml"));
        assert!(!claims.holds(".claude/backlog.toml/child"));
        assert!(claims.holders(".claude/backlog.toml").is_empty());
    }

    #[test]
    fn flow_paths_name_the_slug_directories() {
        let paths = FlowPaths::new("demo");
        assert_eq!(paths.store_dir, ".claude/flows/demo/");
        assert_eq!(paths.docs_dir, "docs/flows/demo/");
        assert_eq!(paths.run_notes_dir, "docs/flows/demo/notes/run/");
        assert!(
            paths
                .exempt_stores
                .contains(&".claude/backlog.toml".to_string())
        );
        assert!(
            paths
                .exempt_stores
                .contains(&".claude/inputs.toml.sha256".to_string())
        );
        assert!(
            paths
                .exempt_stores
                .contains(&".claude/owners.toml".to_string())
        );
    }
}
