Status: done — git's NUL-separated path lists are split by `git_stdin::nul_split` alone

```toml run-note
files_touched = [
  "tomlctl/src/git_stdin.rs",
  "tomlctl/src/gate/base.rs",
  "tomlctl/src/gate/run_list.rs",
  "tomlctl/src/repo_files.rs",
  "tomlctl/src/review/runs.rs",
  "tomlctl/src/review/survey.rs",
  "tomlctl/src/review/bounds.rs",
  "tomlctl/src/review/cells/mod.rs",
  "tomlctl/src/flow/tracking.rs",
  "tomlctl/src/plan/task_check.rs",
]

[[provides]]
symbol = "git_stdin::nul_split"
path = "tomlctl/src/git_stdin.rs"
use = "split a NUL-separated list of paths from git into strings"
changed = ""
owns = "splitting git's NUL-separated path list"

[[reuse]]
need = "split git's NUL-separated path list"
found = "tomlctl/src/gate/base.rs nul_split"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 134"
result = "pass"
```

## What changed

- `tomlctl/src/git_stdin.rs`: `nul_split` moved here from `gate/base.rs` unchanged; `ignored_of` calls it; the module header names path lists.
- `gate/base.rs`, `review/runs.rs`, `review/survey.rs`, `review/bounds.rs`, `review/cells/mod.rs`, `flow/tracking.rs`, `plan/task_check.rs`: each copy now calls it. `flow/tracking.rs` passes the bytes of the decoded text.
- `gate/run_list.rs` and `repo_files.rs`: two more copies, folded in under request Q8. Both paths (p1, p2) were granted.

No user of any copy sees a difference.

The other NUL splits found by `tomlctl sweep` read records (`--numstat`, `ls-tree`, `--name-status`, log, status and `check-ignore -v` output), not a plain path list, and are left as they are.

The task check's test selection does not cover the `gate::run_list` or `repo_files` tests; those are left to the milestone gate. It applied one format fix to `gate/base.rs`.
