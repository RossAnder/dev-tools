//! Running git with input on its stdin.

use std::io::{self, Write};
use std::process::{Command, Output, Stdio};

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
    use std::path::Path;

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
}
