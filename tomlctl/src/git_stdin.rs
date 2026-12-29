//! Running git against one repository: the command that reads the repository
//! at a given root and no other, running it with or without input on its
//! stdin, the error a failed run gives, what git says of a commit, of the
//! repository's shared directory and of which paths are ignored, and reading
//! its path lists and its `--numstat` and `ls-tree` output.

use std::collections::BTreeSet;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use anyhow::Result;

use crate::errors::{ErrorKind, tagged_err};

/// What a git hook exports to name its own repository. Any of them left in
/// the environment outranks `-C`.
const REPOSITORY_ENV: [&str; 5] = [
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_INDEX_FILE",
    "GIT_COMMON_DIR",
    "GIT_OBJECT_DIRECTORY",
];

/// `git -C root`, cleared of the variables a git hook exports, so `root`
/// alone decides which repository is read.
pub fn git_at(root: &Path) -> Command {
    let mut cmd = Command::new("git");
    cmd.arg("-C").arg(root);
    for name in REPOSITORY_ENV {
        cmd.env_remove(name);
    }
    cmd
}

/// The stdout of `cmd`, or an error naming it `what` when git did not start
/// or exited non-zero.
pub(crate) fn git_stdout(cmd: &mut Command, what: &str) -> Result<Vec<u8>> {
    let out = git_output(cmd, what)?;
    if !out.status.success() {
        return Err(git_failed(what, &out));
    }
    Ok(out.stdout)
}

/// The stdout of `cmd` with `input` on its stdin, or an error naming it `what`
/// when git did not start, exited with a code not in `accepted`, or left some
/// of the input unread.
pub(crate) fn git_stdout_fed(
    cmd: &mut Command,
    input: &[u8],
    accepted: &[i32],
    what: &str,
) -> Result<Vec<u8>> {
    let (out, written) = output_with_input(cmd.stderr(Stdio::piped()), input)
        .map_err(|e| git_not_started(what, &e))?;
    // The status comes first: git that refuses its command stops reading, and
    // the write's broken pipe would hide git's own reason.
    if !out
        .status
        .code()
        .is_some_and(|code| accepted.contains(&code))
    {
        return Err(git_failed(what, &out));
    }
    written.map_err(|e| {
        tagged_err(
            ErrorKind::Other,
            None,
            format!("{what} did not read all of its input: {e}"),
        )
    })?;
    Ok(out.stdout)
}

/// Run `cmd` for a caller that reads the exit status itself; an error only
/// when git did not start.
pub(crate) fn git_output(cmd: &mut Command, what: &str) -> Result<Output> {
    cmd.output().map_err(|e| git_not_started(what, &e))
}

/// The stdout of `git -C root <args>`, when it ran and succeeded. What git
/// wrote to stderr is dropped.
pub(crate) fn git_quiet(root: &Path, args: &[&str]) -> Option<Vec<u8>> {
    let out = git_at(root).args(args).output().ok()?;
    out.status.success().then_some(out.stdout)
}

/// The paths of a NUL-separated list from git, empty parts left out and bytes
/// that are no UTF-8 replaced.
pub(crate) fn nul_split(bytes: &[u8]) -> Vec<String> {
    bytes
        .split(|b| *b == 0)
        .filter(|part| !part.is_empty())
        .map(|part| String::from_utf8_lossy(part).into_owned())
        .collect()
}

/// One file of a `--numstat` output.
pub(crate) struct NumstatFile<'a> {
    /// A binary file has no line counts: both are 0.
    pub(crate) added: i64,
    pub(crate) deleted: i64,
    /// The new path of a renamed file.
    pub(crate) path: &'a str,
}

/// The files of one `--numstat -z` output. The output must be the `-z` form:
/// there a renamed file has an empty path in its record, and its old and new
/// paths follow as fields of their own.
pub(crate) fn numstat_files(numstat: &str) -> impl Iterator<Item = NumstatFile<'_>> {
    let mut fields = numstat.split('\0');
    std::iter::from_fn(move || {
        loop {
            let mut columns = fields.next()?.splitn(3, '\t');
            let (Some(added), Some(deleted), Some(path)) =
                (columns.next(), columns.next(), columns.next())
            else {
                continue;
            };
            let path = if path.is_empty() {
                fields.nth(1).unwrap_or_default()
            } else {
                path
            };
            return Some(NumstatFile {
                added: added.parse().unwrap_or(0),
                deleted: deleted.parse().unwrap_or(0),
                path,
            });
        }
    })
}

/// One entry of an `ls-tree` listing.
pub(crate) struct TreeEntry<'a> {
    pub(crate) mode: &'a str,
    pub(crate) id: &'a str,
    pub(crate) path: &'a str,
}

/// The entries of one `ls-tree -r -z` listing, `None` for one that is not
/// `<mode> <type> <id>`, a tab and the path.
pub(crate) fn tree_entries(listing: &str) -> impl Iterator<Item = Option<TreeEntry<'_>>> {
    listing
        .split('\0')
        .filter(|entry| !entry.is_empty())
        .map(|entry| {
            let (meta, path) = entry.split_once('\t')?;
            let mut columns = meta.split(' ');
            let mode = columns.next()?;
            let id = columns.nth(1)?;
            Some(TreeEntry { mode, id, path })
        })
}

/// The full sha of the commit `rev` names in the repository at `root`, or
/// `None` when it names none, an ambiguous abbreviation included.
/// `--end-of-options` keeps a rev starting with `-` from reaching git as an
/// option; `^{commit}` refuses a tree or blob.
pub(crate) fn commit_of(root: &Path, rev: &str) -> Result<Option<String>> {
    let out = git_output(
        git_at(root)
            .args(["rev-parse", "--verify", "--quiet", "--end-of-options"])
            .arg(format!("{rev}^{{commit}}")),
        "git rev-parse",
    )?;
    let sha = String::from_utf8_lossy(&out.stdout).trim().to_string();
    Ok((out.status.success() && !sha.is_empty()).then_some(sha))
}

/// The full sha of `HEAD`'s commit, or an error when it has none.
pub(crate) fn head_commit(root: &Path) -> Result<String> {
    commit_of(root, "HEAD")?.ok_or_else(|| {
        tagged_err(
            ErrorKind::Other,
            None,
            format!(
                "`HEAD` names no commit in {}: it is no git repository, or nothing is \
                 committed yet",
                root.display()
            ),
        )
    })
}

/// Whether `ancestor` is `descendant` or in its history. `merge-base
/// --is-ancestor` exits 1 for "no" and higher for an error.
pub(crate) fn is_ancestor(root: &Path, ancestor: &str, descendant: &str) -> Result<bool> {
    let what = format!("git merge-base --is-ancestor {ancestor} {descendant}");
    let out = git_output(
        git_at(root).args(["merge-base", "--is-ancestor", ancestor, descendant]),
        &what,
    )?;
    match out.status.code() {
        Some(0) => Ok(true),
        Some(1) => Ok(false),
        _ => Err(git_failed(&what, &out)),
    }
}

/// What `git check-ignore -z --stdin` prints for `paths`, relative to `root`:
/// the ignored ones, or with `verbose` the `-v` records; nothing when none is
/// ignored. Git fails for the whole list over one path beyond a symbolic link
/// or inside a submodule, so the caller keeps such paths out or, on an error,
/// asks for each path alone.
pub(crate) fn check_ignore<'a>(
    root: &Path,
    paths: impl IntoIterator<Item = &'a str>,
    verbose: bool,
) -> Result<Vec<u8>> {
    let input: Vec<u8> = paths
        .into_iter()
        .flat_map(|path| path.bytes().chain([0]))
        .collect();
    let mut cmd = git_at(root);
    cmd.args(["check-ignore", "-z", "--stdin"]);
    if verbose {
        cmd.arg("-v");
    }
    // Exit 1 means no path is ignored.
    git_stdout_fed(&mut cmd, &input, &[0, 1], "git check-ignore")
}

/// The ones of `paths`, relative to `root`, that git ignores, or git's refusal
/// of the whole list, as [`check_ignore`] has it. No paths ask git nothing.
pub(crate) fn ignored_of<'a>(
    root: &Path,
    paths: impl IntoIterator<Item = &'a str>,
) -> Result<BTreeSet<String>> {
    let mut paths = paths.into_iter().peekable();
    if paths.peek().is_none() {
        return Ok(BTreeSet::new());
    }
    let printed = check_ignore(root, paths, false)?;
    Ok(nul_split(&printed).into_iter().collect())
}

/// The git directory every worktree of the repository at `root` shares, with
/// git's relative answer joined onto `root` and its links unresolved.
pub(crate) fn common_git_dir(root: &Path) -> Result<PathBuf> {
    let what = "git rev-parse --git-common-dir";
    let out = git_stdout(git_at(root).args(["rev-parse", "--git-common-dir"]), what)?;
    let common = std::str::from_utf8(&out).map_err(|_| {
        tagged_err(
            ErrorKind::Other,
            None,
            format!("{what}: the path is not UTF-8"),
        )
    })?;
    Ok(root.join(common.trim()))
}

/// The error for a git run named `what` that could not be started.
pub(crate) fn git_not_started(what: &str, e: &io::Error) -> anyhow::Error {
    tagged_err(ErrorKind::Other, None, format!("{what}: {e}"))
}

/// The error for a git run named `what` that exited with a status its caller
/// does not accept, carrying its stderr.
pub(crate) fn git_failed(what: &str, out: &Output) -> anyhow::Error {
    let stderr = String::from_utf8_lossy(&out.stderr);
    tagged_err(
        ErrorKind::Other,
        None,
        format!("{what} failed: {}", stderr.trim()),
    )
}

/// Run `cmd` with `input` on its stdin, written from a thread so a full output
/// pipe cannot stall git, and its stdout captured. Stderr is inherited unless
/// the caller sets it. The second value is how the write went: it fails when
/// git exits before reading everything.
pub(crate) fn output_with_input(
    cmd: &mut Command,
    input: &[u8],
) -> io::Result<(Output, io::Result<()>)> {
    let mut child = cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).spawn()?;
    let mut stdin = child.stdin.take().expect("stdin is piped");
    std::thread::scope(|scope| {
        let writer = scope.spawn(move || stdin.write_all(input));
        let out = child.wait_with_output();
        let written = writer
            .join()
            .unwrap_or_else(|_| Err(io::Error::other("the stdin writer panicked")));
        Ok((out?, written))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{git, git_available, git_command};

    #[test]
    fn a_failed_run_is_an_error_naming_it_and_a_quiet_one_is_none() {
        if !git_available() {
            return;
        }
        let dir = tempfile::tempdir().unwrap();
        git(dir.path(), &["init", "-q"]);
        let args = ["rev-parse", "--verify", "HEAD"];
        let err = git_stdout(git_at(dir.path()).args(args), "git rev-parse").unwrap_err();
        assert!(
            err.to_string().starts_with("git rev-parse failed: fatal"),
            "{err}"
        );
        assert_eq!(git_quiet(dir.path(), &args), None);
        assert!(git_quiet(dir.path(), &["rev-parse", "--git-dir"]).is_some());
    }

    #[test]
    fn a_rev_with_no_commit_is_none_and_an_ancestor_test_of_one_is_an_error() {
        if !git_available() {
            return;
        }
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        git(root, &["init", "-q"]);
        assert_eq!(commit_of(root, "HEAD").unwrap(), None);
        assert!(head_commit(root).is_err());

        for message in ["one", "two"] {
            git(
                root,
                &[
                    "-c",
                    "user.name=t",
                    "-c",
                    "user.email=t@example.invalid",
                    "-c",
                    "commit.gpgsign=false",
                    "commit",
                    "-q",
                    "--allow-empty",
                    "-m",
                    message,
                ],
            );
        }
        let head = head_commit(root).unwrap();
        assert_eq!(commit_of(root, &head[..12]).unwrap(), Some(head.clone()));
        assert_eq!(commit_of(root, "HEAD^{tree}").unwrap(), None);
        assert!(is_ancestor(root, "HEAD^", &head).unwrap());
        assert!(!is_ancestor(root, &head, "HEAD^").unwrap());
        let err = is_ancestor(root, "absent", &head).unwrap_err().to_string();
        assert!(err.contains("absent") && err.contains(&head), "{err}");
    }

    #[test]
    fn check_ignore_names_the_ignored_paths_and_fails_outside_a_repository() {
        if !git_available() {
            return;
        }
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        assert!(check_ignore(root, ["a.log"], false).is_err());

        git(root, &["init", "-q"]);
        std::fs::write(root.join(".gitignore"), "*.log\n").unwrap();
        let asked = |paths: &[&str], verbose| {
            let out = check_ignore(root, paths.iter().copied(), verbose).unwrap();
            String::from_utf8(out).unwrap()
        };
        assert_eq!(asked(&["a.md", "a.log"], false), "a.log\0");
        assert_eq!(asked(&["a.log"], true), ".gitignore\x001\0*.log\0a.log\0");
        assert_eq!(asked(&["a.md"], false), "");
    }

    #[test]
    fn ignored_paths_come_back_as_a_set() {
        if !git_available() {
            return;
        }
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        assert!(ignored_of(root, ["a.log"]).is_err());
        assert!(ignored_of(root, []).unwrap().is_empty());

        git(root, &["init", "-q"]);
        std::fs::write(root.join(".gitignore"), "*.log\n").unwrap();
        let ignored = ignored_of(root, ["b.log", "a.md", "a.log"]).unwrap();
        assert_eq!(Vec::from_iter(ignored), ["a.log", "b.log"]);
        assert!(ignored_of(root, ["a.md"]).unwrap().is_empty());
    }

    #[test]
    fn output_larger_than_a_pipe_does_not_stall_the_write() {
        if !git_available() {
            return;
        }
        let dir = tempfile::tempdir().unwrap();
        git(dir.path(), &["init", "-q"]);
        let input = "0123456789\n".repeat(200_000);
        let (out, written) = output_with_input(
            git_command(dir.path()).args(["cat-file", "--batch-check"]),
            input.as_bytes(),
        )
        .unwrap();
        written.unwrap();
        let stdout = String::from_utf8(out.stdout).unwrap();
        let missing = stdout.lines().filter(|l| l.ends_with(" missing")).count();
        assert_eq!(missing, 200_000);
    }

    #[test]
    fn input_git_never_reads_fails_the_write_and_not_the_run() {
        if !git_available() {
            return;
        }
        let (out, written) = output_with_input(
            git_command(Path::new(".")).arg("--version"),
            &vec![b'x'; 1 << 20],
        )
        .unwrap();
        assert!(out.status.success());
        assert!(written.is_err());
    }

    #[test]
    fn a_refused_run_reports_gits_own_error_before_a_failed_write() {
        if !git_available() {
            return;
        }
        let input = vec![b'x'; 1 << 20];
        let fed = |arg: &str| {
            git_stdout_fed(git_command(Path::new(".")).arg(arg), &input, &[0], "git x")
                .unwrap_err()
                .to_string()
        };
        let refused = fed("--no-such-option");
        assert!(
            refused.starts_with("git x failed: ") && refused.contains("--no-such-option"),
            "{refused}"
        );
        let unread = fed("--version");
        assert!(
            unread.starts_with("git x did not read all of its input: "),
            "{unread}"
        );
    }
}
