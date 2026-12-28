//! How large a milestone's change is, read from the commits stamped on its
//! rows each time it is asked for.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde_json::{Value as JsonValue, json};

use crate::git_stdin::{commit_of, git_quiet, numstat_files};

/// What marks a file's path as a test's, in any letter case.
const TEST_MARKS: [&str; 2] = ["test", "spec"];

#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct ChangeSize {
    added: i64,
    deleted: i64,
    /// The added lines that are in test files.
    added_in_tests: i64,
    new_files: usize,
    deleted_files: usize,
}

impl ChangeSize {
    /// The size of the commits `stamps` name together, each counted once.
    /// `None` when there is no stamp or git cannot read one of them.
    pub(super) fn of<'a>(root: &Path, stamps: impl Iterator<Item = &'a str>) -> Option<Self> {
        let stamps: BTreeSet<&str> = stamps.collect();
        let commits: BTreeSet<String> = stamps
            .into_iter()
            .map(|stamp| commit_of(root, stamp).ok().flatten())
            .collect::<Option<_>>()?;
        if commits.is_empty() {
            return None;
        }
        let mut size = Self::default();
        // Files added less files deleted, by path, so a file one commit adds
        // and another deletes is neither new nor deleted.
        let mut files: BTreeMap<String, i64> = BTreeMap::new();
        for commit in &commits {
            size.count_lines(&shown(root, commit, &["--numstat"])?);
            let listed = shown(root, commit, &["--name-status", "--diff-filter=AD"])?;
            let mut fields = listed.split('\0');
            while let (Some(status), Some(path)) = (fields.next(), fields.next()) {
                *files.entry(path.to_string()).or_default() += if status == "A" { 1 } else { -1 };
            }
        }
        size.new_files = files.values().filter(|net| **net > 0).count();
        size.deleted_files = files.values().filter(|net| **net < 0).count();
        Some(size)
    }

    /// Adds the lines of one `--numstat -z` output.
    fn count_lines(&mut self, numstat: &str) {
        for file in numstat_files(numstat) {
            self.added += file.added;
            self.deleted += file.deleted;
            if is_test(file.path) {
                self.added_in_tests += file.added;
            }
        }
    }

    fn net(&self) -> i64 {
        self.added - self.deleted
    }

    /// `None` when no line was added.
    fn test_percent(&self) -> Option<i64> {
        percent(self.added_in_tests, self.added)
    }

    pub(super) fn to_json(&self) -> JsonValue {
        json!({
            "added": self.added,
            "deleted": self.deleted,
            "net": self.net(),
            "new_files": self.new_files,
            "deleted_files": self.deleted_files,
            "test_percent": self.test_percent(),
        })
    }

    /// The size as one line of text, without its line end.
    pub(super) fn line(&self) -> String {
        let net = self.net();
        let sign = match net {
            0 => "",
            1.. => "+",
            _ => "-",
        };
        let lines = if net.abs() == 1 { "line" } else { "lines" };
        let new = match self.new_files {
            0 => "no new files".to_string(),
            1 => "1 new file".to_string(),
            n => format!("{n} new files"),
        };
        let deleted = match self.deleted_files {
            0 => String::new(),
            n => format!(", {n} deleted"),
        };
        let tests = self
            .test_percent()
            .map(|share| format!(", {share}% of the added lines are tests"))
            .unwrap_or_default();
        format!(
            "{sign}{} {lines} net, {new}{deleted}{tests}",
            thousands(net.unsigned_abs())
        )
    }
}

/// `part` as a whole percentage of `whole`, `None` when there is no whole.
pub(super) fn percent(part: i64, whole: i64) -> Option<i64> {
    (whole > 0).then(|| (part * 100 + whole / 2) / whole)
}

/// What `git show` prints of the commit's files in the form `flags` ask for,
/// NUL-separated, with a renamed file as one file.
fn shown(root: &Path, commit: &str, flags: &[&str]) -> Option<String> {
    let mut args = vec![
        "show",
        "--format=",
        // `log.showSignature` would print each signature ahead of the files.
        "--no-show-signature",
        "--no-ext-diff",
        "--find-renames",
        "-z",
    ];
    args.extend(flags);
    args.push(commit);
    let out = git_quiet(root, &args)?;
    Some(String::from_utf8_lossy(&out).into_owned())
}

fn is_test(path: &str) -> bool {
    let path = path.to_lowercase();
    !path.ends_with(".md") && TEST_MARKS.iter().any(|mark| path.contains(mark))
}

/// `n` with a comma between each three digits.
fn thousands(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_size_reads_as_one_line() {
        let line = |added, deleted, added_in_tests, new_files, deleted_files| {
            ChangeSize {
                added,
                deleted,
                added_in_tests,
                new_files,
                deleted_files,
            }
            .line()
        };
        assert_eq!(
            line(1300, 60, 533, 6, 0),
            "+1,240 lines net, 6 new files, 41% of the added lines are tests"
        );
        assert_eq!(
            line(10, 1_234_577, 0, 0, 2),
            "-1,234,567 lines net, no new files, 2 deleted, 0% of the added lines are tests"
        );
        assert_eq!(line(0, 1, 0, 1, 0), "-1 line net, 1 new file");
        assert_eq!(line(0, 0, 0, 0, 0), "0 lines net, no new files");
    }

    #[test]
    fn a_renamed_file_counts_under_its_new_path_and_a_binary_one_not_at_all() {
        let mut size = ChangeSize::default();
        size.count_lines(
            "4\t1\t\0tests/old.rs\0src/new.rs\0-\t-\ttests/a.png\x003\t0\tsrc/UserSpec.cs\0",
        );
        assert_eq!(
            size,
            ChangeSize {
                added: 7,
                deleted: 1,
                added_in_tests: 3,
                ..ChangeSize::default()
            }
        );
    }
}
