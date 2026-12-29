Status: done — one function runs git with input on its stdin and says why it failed, git's own error first

```toml run-note
files_touched = [
  "tomlctl/src/git_stdin.rs",
  "tomlctl/src/flow/tracking.rs",
  "tomlctl/src/review/survey.rs",
  "tomlctl/src/gate/base.rs",
  "tomlctl/src/gates_config.rs",
]

[[provides]]
symbol = "git_stdin::git_stdout_fed"
path = "tomlctl/src/git_stdin.rs"
use = "the stdout of a git command fed input on its stdin, given the exit codes the caller accepts; the error says that git did not start, then why git refused, then that it left input unread"
changed = ""

[[provides]]
symbol = "git_stdin::check_ignore"
path = "tomlctl/src/git_stdin.rs"
use = "ask git which of a list of paths are ignored, plain or with the -v records"
changed = "a write cut short reads `git check-ignore did not read all of its input: <reason>` in place of `git check-ignore: <reason>`"

[[reuse]]
need = "run git with input on its stdin and turn its failure into an error"
found = "tomlctl/src/git_stdin.rs check_ignore"
did = "extended"

[[reuse]]
need = "ask whether the gates config is ignored"
found = "tomlctl/src/git_stdin.rs check_ignore"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 89"
result = "pass"
```

## What changed

- `tomlctl/src/git_stdin.rs`: `git_stdout_fed` takes over the order `check_ignore` had in its body, and `check_ignore` calls it with exits 0 and 1 accepted. The new test feeds 1 MiB to a git command that refuses its option, and to one that succeeds without reading, and checks which error each gives.
- `tomlctl/src/flow/tracking.rs`: `remove_cached` calls it, accepting 0 alone.
- `tomlctl/src/review/survey.rs`: `read_tree` calls it and maps the error to its `String`.
- `tomlctl/src/gate/base.rs`: `git_fed` is gone; `rev_kinds` calls the shared function.
- `tomlctl/src/gates_config.rs`: `ignored` asks `check_ignore` for its one path. An exit of 0 or 1 is now read in `check_ignore` alone.

`output_with_input` stays for the shared function and the two readers that turn every failure into `None`.

## Messages that read differently

- `git rm --cached`, refused with a long list: git's own error (`git rm --cached failed: <stderr>`) in place of `git rm --cached: Broken pipe`.
- `git cat-file --batch`, `git rm --cached` and `git check-ignore`, input cut short though git exited well: `<command> did not read all of its input: <reason>`. The first read `git cat-file input: <reason>`, the other two `<command>: <reason>`.
- `git cat-file --batch-check`, the same case: that message is new. The short write was dropped before, and showed only as a wrong count of answers.
- The gates config's ignore check: `.claude/gates.toml: git check-ignore failed: <stderr>` in place of `git check-ignore .claude/gates.toml failed: <stderr>`.

## Checks

The first call of the task check applied formatting to three files; the second passed all ten checks. The existing tests of the four callers were not run by hand and are left to the milestone's gate.
