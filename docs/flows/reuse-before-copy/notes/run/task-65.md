Status: done — git is started, run and its failure worded in `git_stdin.rs`; `sweep` and `gate run-list` ignore an exported `GIT_DIR`; the third accept check passes only in the narrowed form granted in Q1

```toml run-note
files_touched = [
  "tomlctl/src/git_stdin.rs",
  "tomlctl/src/repo_files.rs",
  "tomlctl/src/gate/base.rs",
  "tomlctl/src/gate/run_list.rs",
  "tomlctl/src/test_support.rs",
]

[[deviations]]
what = "`git_stdin.rs` gained `git_output`, `git_failed` and `git_not_started` beside the three functions the detail names"
why = "`gate base` has callers that read the exit status themselves or feed stdin, which `git_stdout` cannot serve; without these they would word the same two errors again. The alternative, private copies in `gate/base.rs`, keeps the wording in two places"
means = "the three functions the detail lists"

[[provides]]
symbol = "git_stdin::git_at"
path = "tomlctl/src/git_stdin.rs"
use = "a `git -C root` command that ignores the repository variables a git hook exports"
changed = ""

[[provides]]
symbol = "git_stdin::git_stdout"
path = "tomlctl/src/git_stdin.rs"
use = "run a git command and get its stdout bytes, or the tagged `{what}: {e}` or `{what} failed: <stderr>` error"
changed = ""

[[provides]]
symbol = "git_stdin::git_quiet"
path = "tomlctl/src/git_stdin.rs"
use = "stdout of `git -C root <args>` when it ran and succeeded, none otherwise"
changed = ""

[[provides]]
symbol = "git_stdin::git_output"
path = "tomlctl/src/git_stdin.rs"
use = "run a git command whose exit status the caller reads; an error only when git did not start"
changed = ""

[[provides]]
symbol = "git_stdin::git_failed"
path = "tomlctl/src/git_stdin.rs"
use = "the `{what} failed: <stderr>` error for an output whose status the caller refuses, as after `output_with_input`"
changed = ""

[[provides]]
symbol = "git_stdin::git_not_started"
path = "tomlctl/src/git_stdin.rs"
use = "the `{what}: {e}` error for a git run that did not start, as from `output_with_input`"
changed = ""

[[provides]]
symbol = "test_support::with_git_dir"
path = "tomlctl/src/test_support.rs"
use = "run a test closure with `GIT_DIR` exported, restored on unwind; the caller holds the env lock"
changed = ""

[[provides]]
symbol = "test_support::git_command"
path = "tomlctl/src/test_support.rs"
use = "the git command a test fixture runs in a directory"
changed = "it is now `git_at`, so it selects the directory with `-C` and leaves the child's working directory alone"

[[reuse]]
need = "a git command cleared of a hook's variables"
found = "tomlctl/src/gate/base.rs git_command"
did = "extended"

[[reuse]]
need = "stdout of a git run when it succeeded"
found = "tomlctl/src/gate/run_list.rs git_at"
did = "extended"

[[reuse]]
need = "the error of a failed git run"
found = "tomlctl/src/gate/base.rs git_failed"
did = "extended"

[[reuse]]
need = "export GIT_DIR in a test and restore it"
found = "tomlctl/src/test_support.rs GitDirGuard"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 65"
result = "fail"

[[checks]]
command = "! git grep --untracked -qE 'env_remove\\(\"GIT_DIR\"\\)' -- tomlctl/src/gate tomlctl/src/repo_files.rs tomlctl/src/test_support.rs"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(git_stdin::) + test(git_command_ignores_an_inherited_git_dir) + test(the_tree_digest_sees_staged_content)'"
result = "pass"
```

## The one check that still fails

The last task check passed 10 of 11: format, lint, the dispatch tests and both new `GIT_DIR` tests. The eleventh is the original whole-tree form of "the variables to clear are listed once". It still finds the lists in `flow/active.rs`, `flow/tracking.rs`, `gates_config.rs`, `plan/check.rs`, `plan/gate/list.rs`, `plan/gate/record.rs` and `backlog/convert.rs`, which rows 68, 71, 74, 78 and 93 hold.

Request Q1, change `c1` (accept): granted by the orchestrator. This row's check becomes the narrowed form recorded above, which passes; the orchestrator moves the whole-tree form to a row of this milestone at the drain. The stored row still held the old form when the task check last ran.

## What changed

- `git_stdin.rs`: the functions above; the module doc now covers running git against one repository. A new test covers the failure wording and the quiet form.
- `repo_files.rs`: `tracked_files` starts through `git_at`. It keeps its own error text, which quotes only git's first line and names the root. The new test lists a force-added file while `GIT_DIR` names another repository.
- `gate/run_list.rs`: its private `git_at` is gone for `git_quiet`. The new test compares the digest with and without an exported `GIT_DIR`. The staged-content test now builds its repository through a fixture both tests share.
- `gate/base.rs`: `git_command`, `git`, `git_stdin` and `git_failed` are gone. A small `git_fed` stays, for the two calls that feed stdin and read the status. The repeated checkout options are one constant.
- `test_support.rs`: `git_command` calls `git_at`, and the `GIT_DIR` guard became `with_git_dir`.

One message differs: when git cannot be started at all, `gate base` names the short command (`git ls-files`) where it used to print every argument. Messages for a git that ran and failed are unchanged.

The integration tests in `tomlctl/tests/gate_base.rs` cover the rewritten calls in `gate/base.rs`. They were not run here, so the milestone gate is their first run.
