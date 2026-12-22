Status: done — made the three CLAUDE.md edits

```toml run-note
files_touched = ["CLAUDE.md"]

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 60"
result = "pass"
```

## What changed

`CLAUDE.md`:

- Developer setup: added the rule that a tomlctl version bump or dependency change commits the refreshed root `Cargo.lock`. `scripts/gate-stamp.sh` confirms the workspace clippy step runs `--locked`.
- Review: the choice of what to fix is the user's, except for the mechanical and cited edits `/review-plan` applies to a plan not yet approved.
- Planning: plan records are written only through `tomlctl` verbs, naming `review apply` and `review schedule` alongside `plan` and `tasks`.

The task check ran no commands, since no gate's files form covers `CLAUDE.md` and the task owns no accept check of its own. The accept check is run by the gate.
