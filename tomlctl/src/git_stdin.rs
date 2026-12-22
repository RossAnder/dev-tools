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
