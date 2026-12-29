Status: done — the workspace clippy files form now lints every target, tests included

```toml run-note
files_touched = [".claude/gates.toml"]

[[reuse]]
need = "a lint form that covers test files"
found = ".claude/gates.toml workspace-clippy entry"
did = "extended"

[[tangential]]
kind = "debt"
area = "scripts/gate-stamp.sh"
summary = "The workspace-clippy step (scripts/gate-stamp.sh line 36) runs without --all-targets, so the milestone gate step and the commit hook do not lint test targets."
why = "The per-task form now lints test code, but a later cross-task breakage in test files can pass the gate step and the hook."
proposal = "Add --all-targets to the workspace-clippy command in scripts/gate-stamp.sh."

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 131"
result = "pass"
```

## What changed

`.claude/gates.toml`: the `files` value of the workspace clippy entry gained `--all-targets`. The comment above the xtask nextest entry now says the clippy form compiles xtask's tests but runs none, so that entry is still the only form that runs them. No other entry changed, and no nextest entry was added.

The accept check `cargo clippy --workspace --locked --all-targets` is run by the gate and was not run here. The task check did not run the edited form itself, since `.claude/gates.toml` is not in that entry's `paths`.
