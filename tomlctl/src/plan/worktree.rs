//! The git working-tree reads the plan verbs share: `git status` over the
//! tree, and which paths an ignore rule hides.

use std::collections::BTreeSet;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use anyhow::Result;

use crate::errors::{ErrorKind, tagged_err};

/// The working tree's changed and untracked files, less any under a `skip`
/// prefix. `-z` hands over every path verbatim, and `--no-renames` reports a
/// rename as its deleted source and its new path.
pub(super) fn uncommitted(root: &Path, skip: &[String]) -> Result<BTreeSet<String>> {
    Ok(parse_status(&git_status(root, &[], &[])?, skip))
}

/// The raw `-z` output of the status read `uncommitted` makes, with `extra`
/// flags added and narrowed to `pathspecs` when any are given.
pub(super) fn git_status(root: &Path, extra: &[&str], pathspecs: &[String]) -> Result<String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args([
            "status",
            "--porcelain=v1",
            "-z",
            "--no-renames",
            "--untracked-files=all",
        ])
        .args(extra)
        .arg("--")
        .args(pathspecs)
        .output()
        .map_err(|e| tagged_err(ErrorKind::Other, None, format!("git status: {e}")))?;
    if !out.status.success() {
        return Err(tagged_err(
            ErrorKind::Other,
            None,
            format!(
                "git status failed: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            ),
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// Each NUL-terminated entry is two status bytes, a space, then the path.
pub(super) fn status_entries(status: &str) -> impl Iterator<Item = (&str, &str)> {
    status.split('\0').filter_map(|entry| {
        let code = entry.get(..2)?;
        let path = entry.get(3..)?;
        (!path.is_empty()).then_some((code, path))
    })
}

fn parse_status(status: &str, skip: &[String]) -> BTreeSet<String> {
    status_entries(status)
        .map(|(_, path)| path)
        .filter(|path| !skip.iter().any(|dir| path.starts_with(dir.as_str())))
        .map(str::to_string)
        .collect()
}

/// Each of `paths` an ignore rule hides, with the rule as `git check-ignore -v`
/// prints it, `<source>:<line>:<pattern>`. A tracked path is never hidden, and
/// a path matched only by a negated (`!`) rule is not ignored.
pub(super) fn ignore_rules(root: &Path, paths: &[String]) -> Result<Vec<(String, String)>> {
    if paths.is_empty() {
        return Ok(Vec::new());
    }
    let mut child = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["check-ignore", "-v", "-z", "--stdin"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| tagged_err(ErrorKind::Other, None, format!("git check-ignore: {e}")))?;
    let input: Vec<u8> = paths
        .iter()
        .flat_map(|path| path.bytes().chain([0]))
        .collect();
    let mut stdin = child.stdin.take().expect("stdin is piped");
    // Written from its own thread so a full stdout pipe cannot stall the write.
    let writer = std::thread::spawn(move || stdin.write_all(&input));
    let out = child
        .wait_with_output()
        .map_err(|e| tagged_err(ErrorKind::Other, None, format!("git check-ignore: {e}")))?;
    writer
        .join()
        .map_err(|_| {
            tagged_err(
                ErrorKind::Other,
                None,
                "git check-ignore: the stdin writer panicked".to_string(),
            )
        })?
        .map_err(|e| tagged_err(ErrorKind::Other, None, format!("git check-ignore: {e}")))?;
    // Exit 1 means no path is ignored.
    if !matches!(out.status.code(), Some(0 | 1)) {
        return Err(tagged_err(
            ErrorKind::Other,
            None,
            format!(
                "git check-ignore failed: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            ),
        ));
    }
    Ok(parse_check_ignore(&String::from_utf8_lossy(&out.stdout)))
}

/// `-v -z` output is four NUL-terminated fields per path: source, line number,
/// pattern, path.
fn parse_check_ignore(output: &str) -> Vec<(String, String)> {
    let fields: Vec<&str> = output.split('\0').collect();
    fields
        .as_chunks::<4>()
        .0
        .iter()
        .filter(|[_, _, pattern, path]| !pattern.starts_with('!') && !path.is_empty())
        .map(|[source, line, pattern, path]| {
            (path.to_string(), format!("{source}:{line}:{pattern}"))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_entries_drop_their_codes_and_the_flow_directories() {
        let status = " M src/a.rs\0?? docs/flows/s/notes/run/1.md\0 D .claude/flows/s/tasks.toml\0\
                      ?? docs/flows/s2/x.md\0A  sp ace.rs\0";
        let skip = [".claude/flows/s/".to_string(), "docs/flows/s/".to_string()];
        let files = parse_status(status, &skip);
        assert_eq!(
            files.into_iter().collect::<Vec<_>>(),
            ["docs/flows/s2/x.md", "sp ace.rs", "src/a.rs"]
        );
    }

    #[test]
    fn check_ignore_records_drop_negated_rules() {
        let output = ".gitignore\x003\x00*.log\x00a.log\x00\
                      .gitignore\x004\x00!keep.log\x00keep.log\x00";
        assert_eq!(
            parse_check_ignore(output),
            [("a.log".to_string(), ".gitignore:3:*.log".to_string())]
        );
    }
}
