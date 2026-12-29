Status: done — the ignored paths come back as a set from one function that the three callers use

```toml run-note
files_touched = ["tomlctl/src/git_stdin.rs", "tomlctl/src/gate/run_list.rs", "tomlctl/src/backlog/evidence_ops.rs", "tomlctl/src/gate/base.rs"]

[[provides]]
symbol = "git_stdin::ignored_of"
path = "tomlctl/src/git_stdin.rs"
use = "which of a list of repo-relative paths git ignores, as a set of strings, or git's refusal of the whole list"
changed = ""

[[reuse]]
need = "ask git which paths are ignored"
found = "tomlctl/src/git_stdin.rs check_ignore"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 130"
result = "pass"
```

## What changed

- `tomlctl/src/git_stdin.rs`: new `ignored_of` beside `check_ignore`, which it calls; it asks git nothing for an empty list and leaves out the empty last part. New test `ignored_paths_come_back_as_a_set`.
- `tomlctl/src/gate/run_list.rs`: `ignored_paths` calls it, and still asks for each path alone on a refusal.
- `tomlctl/src/backlog/evidence_ops.rs`: `ignored_set` calls it and still gives no answer on a refusal; its empty-list guard moved into the shared function.
- `tomlctl/src/gate/base.rs`: `ignored_under` calls it and still fails on a refusal; `nul_split` stays for the `ls-files` listing.

No caller sees a difference. The run list's set can no longer hold an empty string, which none of its names can be.

The task check applied a format fix to `tomlctl/src/gate/run_list.rs`.
