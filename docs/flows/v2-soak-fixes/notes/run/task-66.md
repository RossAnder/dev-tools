Status: done — a commit stamp must be a 4-to-64-digit hex sha; HEAD, branch names and revision expressions are refused

```toml run-note
files_touched = ["tomlctl/src/tasks/update.rs", "tomlctl/tests/tasks_write.rs", "claude/skills/tomlctl/references/tasks-write.md"]

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 66"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^tasks_write::(update_refuses_a_commit_unresolved_by_git|commit_unresolved_check_passes)/)'"
result = "pass"
```

## What changed

- `tomlctl/src/tasks/update.rs`: `verify_commit` now refuses, before running git, any value that is not 4 to 64 ASCII hex digits, naming the value (through the existing `commit `<value>` names no commit:` prefix) and asking for the sha `git rev-parse HEAD` prints. This replaces the leading-`-` check, which the hex rule subsumes. The rev-parse check stays, so an abbreviated hex sha that resolves still lands and a hex value that resolves nothing is still refused with git's reason.
- `tomlctl/tests/tasks_write.rs`: `update_refuses_a_commit_unresolved_by_git` gains `--commit HEAD`, `--commit main` and `--set commit=HEAD~1`; its value assertion now accepts any of the case values. `HEAD` resolves in the sandbox, so that case shows a resolving ref is refused.
- `claude/skills/tomlctl/references/tasks-write.md`: the `--commit` row says a hex sha of 4 to 64 digits and that refs or revision expressions are refused.

Both tests touched were run narrowly and pass; the task check (format, dispatch tests, workspace clippy) passed.
