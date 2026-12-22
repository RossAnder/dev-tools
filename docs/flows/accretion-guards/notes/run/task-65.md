Status: done — `plan next` names `reproduce` after a duplicate-check fix round, and the engine text routes every path to the gate by way of the duplicate check

```toml run-note
files_touched = [
  "tomlctl/src/plan/next.rs",
  "tomlctl/tests/plan_next.rs",
  "claude/skills/tomlctl/references/plan-next.md",
  "claude/skills/implement-engine/references/apply-rows.md",
  "claude/skills/implement-engine/references/finish-reentry.md",
]

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 65"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^plan_next::.*(duplicates|reproduce)/)'"
result = "pass"
```

## What changed

- `tomlctl/src/plan/next.rs`: `step` counts rows whose add reason opens `duplicates <id>: ` as a fix round, so an apply milestone owes a reproduce check after them, until a reproduce run or a gate run follows. A milestone that fixes no finding is unaffected.
- `tomlctl/tests/plan_next.rs`: `done_duplicates_fix_rows_on_apply_rows_give_reproduce_before_the_gate` covers `reproduce` after the fix row, then `gate` once a later reproduce run finishes.
- `plan-next.md`: the second `reproduce` rule names the `duplicates <id>: ` prefix.
- `apply-rows.md`: `--since-launch` also applies after the duplicate check's fix rows; a milestone that skips the reproduce check, and an empty `launches`, both go on by drain.md, step 6.
- `finish-reentry.md`, "Stamping on re-entry": both routes to the gate pass through the duplicate check when `plan next` names `duplicates`.

The narrow test run passed all 9 selected tests. The new test was not run against the code before the fix. The milestone-wide `reproduce-status` accept check is the gate's and was not run here. The installed `tomlctl` predates this change, so the new `plan next` answer needs a reinstall to take effect.
