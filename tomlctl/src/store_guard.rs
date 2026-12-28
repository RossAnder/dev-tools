//! Refusal of generic writes (`set`, `set-json`, `array-append`, the `items`
//! writers) aimed at a store that a dedicated verb group owns and validates.
//! The target is classified by the trailing components of two paths, and
//! refused when either names a store: the path as given, made absolute with
//! `.` and `..` folded lexically, which catches a `.claude` that is itself a
//! junction or symlink to a differently named directory; and the resolved
//! path, which catches a junction, symlink or 8.3 short name elsewhere that
//! leads into a store. The file and its parents need not exist: an
//! auto-create target is classified too.

use std::ffi::OsStr;
use std::path::{Component, Path, PathBuf};

use anyhow::Result;

use crate::errors::{ErrorKind, tagged_err};
use crate::layout::{
    BACKLOG_STORE, INPUTS_STORE, OWNERS_STORE, PLAN_FILE, REVIEW_STORE_FILE, TASKS_FILE, store_name,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OwnedStore {
    Backlog,
    Inputs,
    Owners,
    Tasks,
    Plan,
    Review,
}

impl OwnedStore {
    fn replacement(self) -> &'static str {
        match self {
            Self::Backlog => {
                "the `backlog` verbs own it: use `backlog add` for new rows, `backlog edit` for \
                 what an item says and how it is sorted (summary, area, kind, need, waits_on, \
                 problem, proposal, value, settled_by, tags, evidence, origin, flow, base_sha or \
                 tier), `backlog triage` for status, `backlog focus` for focus, and \
                 `backlog relate` for related, duplicate_of or supersedes"
            }
            Self::Inputs => {
                "the `inputs` verbs own it: use `inputs add`, `inputs ack`, `inputs handle`, \
                 `inputs answer` or `inputs withdraw`"
            }
            Self::Owners => {
                "the `owners` verbs own it: use `owners add`, which also replaces the entry of a \
                 concern already recorded, or `owners remove`"
            }
            Self::Tasks => {
                "the `tasks` verbs own it: use `tasks update` or `tasks add` for rows, \
                 `plan milestone` for `[[milestones]]` and `plan surface` for a milestone's \
                 surfaces"
            }
            Self::Plan => {
                "the `plan` verbs own it: use `plan decide`, `plan contract`, `plan handover`, \
                 `plan run`, `plan open` and `plan approve`"
            }
            Self::Review => {
                "the `review` verbs own it: write it with `review add`, `review verdict`, \
                 `review resolve` and the other `review` verbs"
            }
        }
    }
}

/// Refuses a generic write to one of the verb-owned stores unless
/// `raw_store` is set. Never fails for any other path, including one that
/// cannot be resolved.
pub(crate) fn refuse_owned_store(path: &Path, raw_store: bool) -> Result<()> {
    if raw_store {
        return Ok(());
    }
    let Some(store) = classify(&lexical(path)).or_else(|| classify(&resolve(path))) else {
        return Ok(());
    };
    Err(tagged_err(
        ErrorKind::Validation,
        Some(path.to_path_buf()),
        format!(
            "{} is a verb-owned store — {}; pass --raw-store to write it generically",
            path.display(),
            store.replacement()
        ),
    ))
}

/// `path` made absolute with `.` and `..` folded, no link followed.
fn lexical(path: &Path) -> PathBuf {
    let absolute = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    fold(PathBuf::new(), absolute.components())
}

/// The path a write to `path` reaches: the deepest existing ancestor
/// canonicalised, with the components below it folded lexically.
fn resolve(path: &Path) -> PathBuf {
    if let Ok(canonical) = path.canonicalize() {
        return canonical;
    }
    let absolute = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    let mut below: Vec<Component<'_>> = Vec::new();
    let mut ancestor = absolute.as_path();
    loop {
        if let Ok(base) = ancestor.canonicalize() {
            return fold(base, below.iter().rev().copied());
        }
        let (Some(parent), Some(last)) = (ancestor.parent(), ancestor.components().next_back())
        else {
            break;
        };
        below.push(last);
        ancestor = parent;
    }
    fold(PathBuf::new(), absolute.components())
}

/// Appends `components` to `base`, dropping `.` and letting `..` pop the
/// component before it.
fn fold<'a>(mut base: PathBuf, components: impl Iterator<Item = Component<'a>>) -> PathBuf {
    for component in components {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                if !base.pop() {
                    base.push(component);
                }
            }
            other => base.push(other),
        }
    }
    base
}

fn classify(resolved: &Path) -> Option<OwnedStore> {
    let names: Vec<String> = resolved
        .components()
        .filter_map(|c| match c {
            Component::Normal(name) => Some(normalise(name)),
            _ => None,
        })
        .collect();
    let tail = |n: usize| names.len().checked_sub(n).map(|start| &names[start..]);
    if let Some([claude, file]) = tail(2)
        && same(claude, ".claude")
    {
        for (store, owned) in [
            (BACKLOG_STORE, OwnedStore::Backlog),
            (INPUTS_STORE, OwnedStore::Inputs),
            (OWNERS_STORE, OwnedStore::Owners),
        ] {
            if same(file, store_name(store)) {
                return Some(owned);
            }
        }
    }
    if let Some([claude, dir, file]) = tail(3)
        && same(claude, ".claude")
        && same(dir, crate::layout::REVIEW_SCOPE_DIR)
        && Path::new(file)
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("toml"))
    {
        return Some(OwnedStore::Review);
    }
    if let Some([claude, flows, _slug, file]) = tail(4)
        && same(claude, ".claude")
        && same(flows, "flows")
    {
        if same(file, TASKS_FILE) {
            return Some(OwnedStore::Tasks);
        }
        if same(file, PLAN_FILE) {
            return Some(OwnedStore::Plan);
        }
        if same(file, REVIEW_STORE_FILE) {
            return Some(OwnedStore::Review);
        }
    }
    None
}

/// Windows opens `name:stream` on the file `name` and drops trailing dots and
/// spaces from a component, so `tasks.toml.` and `tasks.toml::$DATA` reach
/// `tasks.toml`; both are cut back to the name the write lands on.
fn normalise(name: &OsStr) -> String {
    let name = name.to_string_lossy();
    if !cfg!(windows) {
        return name.into_owned();
    }
    let name = name.split(':').next().unwrap_or_default();
    name.trim_end_matches(['.', ' ']).to_string()
}

fn same(name: &str, expected: &str) -> bool {
    if cfg!(windows) {
        name.eq_ignore_ascii_case(expected)
    } else {
        name == expected
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn refused(path: &str) -> bool {
        refuse_owned_store(Path::new(path), false).is_err()
    }

    #[test]
    fn store_guard_refuses_each_owned_store() {
        for path in [
            ".claude/backlog.toml",
            ".claude/inputs.toml",
            ".claude/owners.toml",
            ".claude/flows/x/tasks.toml",
            ".claude/flows/x/plan.toml",
            ".claude/flows/x/review.toml",
            ".claude/review/scope.toml",
        ] {
            assert!(refused(path), "{path} should be refused");
        }
    }

    #[test]
    fn store_guard_refuses_through_parent_segments() {
        assert!(refused(".claude/flows/x/../x/tasks.toml"));
        assert!(refused(".claude/flows/x/./tasks.toml"));
        assert!(refused("unrelated/../.claude/backlog.toml"));
    }

    #[test]
    fn store_guard_refuses_a_target_whose_parents_exist() {
        let dir = tempfile::tempdir().unwrap();
        let flow = dir.path().join(".claude").join("flows").join("x");
        std::fs::create_dir_all(&flow).unwrap();
        assert!(refuse_owned_store(&flow.join("tasks.toml"), false).is_err());
        let existing = flow.join("plan.toml");
        std::fs::write(&existing, "").unwrap();
        assert!(refuse_owned_store(&existing, false).is_err());
        let detour = flow.join("..").join("x").join("plan.toml");
        assert!(refuse_owned_store(&detour, false).is_err());
    }

    #[test]
    fn store_guard_fold_pops_parent_segments() {
        let folded = fold(
            PathBuf::from("base"),
            Path::new("flows/x/../y/./tasks.toml").components(),
        );
        assert_eq!(folded, Path::new("base/flows/y/tasks.toml"));
        let above = fold(PathBuf::new(), Path::new("../tasks.toml").components());
        assert_eq!(above, Path::new("../tasks.toml"));
    }

    #[cfg(windows)]
    #[test]
    fn store_guard_refuses_windows_aliases() {
        assert!(refused(".claude/FLOWS/x/Tasks.TOML"));
        assert!(refused(".claude/backlog.toml."));
        assert!(refused(".claude/backlog.toml::$DATA"));
    }

    #[test]
    fn store_guard_raw_store_allows() {
        for path in [".claude/backlog.toml", ".claude/flows/x/tasks.toml"] {
            assert!(refuse_owned_store(Path::new(path), true).is_ok());
        }
    }

    #[test]
    fn store_guard_allows_unowned_paths() {
        for path in [
            ".claude/flows/x/context.toml",
            ".claude/flows/x/agents.toml",
            ".claude/plan.toml",
            ".claude/tasks.toml",
            ".claude/flows/tasks.toml",
            ".claude/review/scope.json",
            "backlog.toml",
        ] {
            assert!(!refused(path), "{path} should be allowed");
        }
    }

    #[test]
    fn store_guard_message_names_the_replacement_and_bypass() {
        let err = refuse_owned_store(Path::new(".claude/flows/x/tasks.toml"), false).unwrap_err();
        let tagged = err
            .downcast_ref::<crate::errors::TaggedError>()
            .expect("tagged");
        assert!(matches!(tagged.kind, ErrorKind::Validation));
        let message = format!("{err:#}");
        assert!(message.contains("tasks update"), "{message}");
        assert!(message.contains("plan milestone"), "{message}");
        assert!(
            message.contains("pass --raw-store to write it generically"),
            "{message}"
        );
        let err = refuse_owned_store(Path::new(".claude/backlog.toml"), false).unwrap_err();
        let message = format!("{err:#}");
        for verb in [
            "backlog add",
            "backlog edit",
            "backlog triage",
            "backlog focus",
            "backlog relate",
        ] {
            assert!(message.contains(verb), "{message}");
        }
    }
}
