//! `plan/spec-git-index`: a row whose action, detail, means or accept checks
//! tell a worker to change the git index or history (`git rm`, `git add`,
//! `git mv`, `git stage`, `git commit`, `git restore --staged`). Workers never
//! stage or commit; the orchestrator does. A git read is never reported.

use std::sync::OnceLock;

use regex::Regex;

use crate::tasks::finding::{Finding, WARNING};
use crate::tasks::schema::{Store, TaskRow, TaskSpec};

fn pattern() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| {
        Regex::new(
            r"\bgit\s+(?:-[A-Za-z-]+(?:\s+\S+)?\s+)*(?:(rm|add|mv|stage|commit)\b|(restore\b[^\n]*--staged))",
        )
        .expect("the git index pattern is valid")
    })
}

/// The first index-changing git command in `text`, as written.
fn find(text: &str) -> Option<String> {
    pattern().find(text).map(|m| m.as_str().trim().to_string())
}

fn first_hit(row: &TaskRow, spec: Option<&TaskSpec>) -> Option<(&'static str, String)> {
    if let Some(hit) = find(&row.action) {
        return Some(("action", hit));
    }
    if let Some(hit) = find(&row.detail) {
        return Some(("detail", hit));
    }
    let spec = spec?;
    for means in &spec.means {
        if let Some(hit) = find(&means.text).or_else(|| find(&means.detail)) {
            return Some(("means", hit));
        }
    }
    for accept in &spec.accept {
        let hit = find(&accept.check)
            .or_else(|| find(&accept.positive))
            .or_else(|| find(&accept.behaviour));
        if let Some(hit) = hit {
            return Some(("accept", hit));
        }
    }
    None
}

pub(super) fn git_index_findings(tasks: &Store) -> Vec<Finding> {
    tasks
        .items
        .iter()
        .filter_map(|row| {
            let (field, hit) = first_hit(row, tasks.spec_for(&row.r#ref))?;
            Some(Finding {
                class: "plan/spec-git-index",
                severity: WARNING,
                ids: vec![row.id],
                detail: format!(
                    "task {}'s {field} tells a worker to run `{hit}`; a worker never changes the \
                     git index, the orchestrator stages and commits",
                    row.id
                ),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::find;

    #[test]
    fn spec_git_index_reports_a_write() {
        assert!(find("then git rm the old file").is_some());
        assert!(find("run git add -A").is_some());
        assert!(find("git -C repo mv a b").is_some());
        assert!(find("git commit -m x").is_some());
        assert!(find("git restore --staged f").is_some());
    }

    #[test]
    fn spec_git_index_ignores_a_read() {
        assert!(find("git diff -- f").is_none());
        assert!(find("git status --porcelain").is_none());
        assert!(find("git show HEAD").is_none());
        assert!(find("git log -1").is_none());
        assert!(find("git restore f").is_none());
    }
}
