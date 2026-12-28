Status: done — git's `--numstat` output is read by one reader in `git_stdin.rs`

```toml run-note
files_touched = [
  "tomlctl/src/git_stdin.rs",
  "tomlctl/src/plan/change_size.rs",
  "tomlctl/src/review/runs.rs",
]

[[provides]]
symbol = "git_stdin::numstat_files"
path = "tomlctl/src/git_stdin.rs"
use = "the added lines, deleted lines and path of each file in a `--numstat -z` output"
changed = ""

[[reuse]]
need = "read git's --numstat output"
found = "tomlctl/src/plan/change_size.rs count_lines"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 33"
result = "pass"
```

## What changed

- `tomlctl/src/git_stdin.rs`: `numstat_files` and `NumstatFile`, holding the record parsing that
  `count_lines` did; the module header names it.
- `tomlctl/src/plan/change_size.rs`: `count_lines` sums what the reader yields. Its unit test of the
  rename and binary shapes stays there.
- `tomlctl/src/review/runs.rs`: `changed_lines` passes `-z` to `git diff` and sums the reader's counts.
