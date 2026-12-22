Status: done — two tests cover a full output pipe and a write cut short in the git stdin helper

```toml run-note
files_touched = ["tomlctl/src/git_stdin.rs"]

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 35"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --lib -E 'test(/^git_stdin::/)'"
result = "pass"
```

## What changed

`tomlctl/src/git_stdin.rs` gains a `#[cfg(test)] mod tests` with two cases:

- `output_larger_than_a_pipe_does_not_stall_the_write` runs `git cat-file --batch-check` over 200000 lines in a fresh repository, and asserts that the write succeeds and every line comes back as missing.
- `input_git_never_reads_fails_the_write_and_not_the_run` runs `git --version` with 1 MiB of input, and asserts that git succeeds while the write reports an error.

Both use the crate's `git_command` test helper, which drops the inherited git discovery variables, and return early when git is not available. No code outside the test module changed.

The test module was appended and its `Path` import added with shell redirection and `sed`, not the Edit tool. The resulting diff holds only the added test module.
