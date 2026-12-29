Status: done — one function runs `git check-ignore` over a path list, and the three callers use it

```toml run-note
files_touched = ["tomlctl/src/git_stdin.rs", "tomlctl/src/backlog/evidence_ops.rs", "tomlctl/src/plan/worktree.rs", "tomlctl/src/gate/base.rs"]

[[provides]]
symbol = "git_stdin::check_ignore"
path = "tomlctl/src/git_stdin.rs"
use = "ask git which of a list of paths are ignored, plain or with the -v records, as git's raw NUL-separated stdout"
changed = ""
owns = "asking git which of a list of paths are ignored"

[[provides]]
symbol = "plan::worktree::ignore_rules"
path = "tomlctl/src/plan/worktree.rs"
use = "each path an ignore rule hides, with the rule"
changed = "when git stops before reading the whole list, the error is always git's own message, where it could be a broken pipe"

[[reuse]]
need = "run git check-ignore over a list of paths and read its exits"
found = "tomlctl/src/plan/worktree.rs ignore_rules"
did = "extended"

[[reuse]]
need = "run git with input on its stdin, and its errors"
found = "tomlctl/src/git_stdin.rs output_with_input, git_not_started, git_failed"
did = "called"

[[tangential]]
kind = "debt"
area = "tomlctl/src/gates_config.rs"
summary = "`ignored` at tomlctl/src/gates_config.rs:240 runs `git check-ignore -q` for the one config path and reads exits 0, 1 and other by itself"
why = "It is a second reading of the same exits, though over one path and with an error that names the config"
proposal = "Call git_stdin::check_ignore with the one path and test for empty output, if the error may lose the config's name"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 85"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- git_stdin::tests backlog::evidence_ops::tests plan::worktree::tests gate::base::tests"
result = "pass"
```

## What changed

- `tomlctl/src/git_stdin.rs`: `check_ignore` joins the paths with NUL, runs git, reads exit 1 as no path
  ignored and returns git's error on any other failure. Its comment says that git fails for the whole list
  over one path beyond a symbolic link. A new test covers the plain form, the `-v` form, no match, and a
  directory that is no repository.
- `tomlctl/src/backlog/evidence_ops.rs`: `ignored_set` still refuses a path outside the root first and maps
  any error to `None`. A path given twice is now sent to git once, with the same result.
- `tomlctl/src/plan/worktree.rs`: `ignore_rules` keeps its parse of the `-v` records.
- `tomlctl/src/gate/base.rs`: `ignored_under` splits the plain output. `git_fed` stays for `rev_kinds`.

## One difference in an error's words

The old callers disagreed on a failed write to git's stdin: `ignore_rules` reported it before looking at the
exit status, and the other two ignored it. The shared function reads the status first, so git's own message
wins, and reports a failed write only when git otherwise succeeded. Git reads its whole input before it exits
0 or 1, so that last case is not expected in practice. `ignore_rules` fails in the same cases as before; only
the text can differ, when git stops early on a list too large for the pipe.
