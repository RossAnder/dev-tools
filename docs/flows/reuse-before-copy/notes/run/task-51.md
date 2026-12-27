Status: done — `--since-launch` now counts every implement run since the latest finished reproduce run started

```toml run-note
files_touched = [
  "tomlctl/src/plan/emit.rs",
  "tomlctl/src/cli/types/plan.rs",
  "tomlctl/tests/plan_emit.rs",
  "claude/skills/implement-engine/references/apply-rows.md",
  "claude/skills/tomlctl/references/plan-engine.md",
  "claude/skills/tomlctl/references/plan-store.md",
]

[[reuse]]
need = "turn a run's stored start into a comparable time"
found = "tomlctl/src/time.rs instant"
did = "called"

[[reuse]]
need = "which reproduce runs of a milestone count as having checked it, and when the latest started"
found = "tomlctl/src/plan/next.rs reproduce_ran_since"
did = "copied"
why = "it is private and answers only whether one ran after a given time; sharing the filter means editing next.rs, which the task's constraints rule out"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 51"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^plan_emit::reproduce_units/)'"
result = "pass"
```

## What changed

- `tomlctl/src/plan/emit.rs`: `dispatched_files` gathers the tasks of every `implement:<milestone>` run, skipped ones aside, that started after the latest finished `reproduce:<milestone>` run started. An abandoned or open reproduce run does not count as a check. With no finished one, every implement run counts. A counted run with no stored tasks still rules no unit out. A run whose start names no instant is counted, so doubt leads to a check rather than a skipped one.
- `tomlctl/src/cli/types/plan.rs`, `apply-rows.md`, `plan-engine.md` and `plan-store.md`: reworded to match.
- `tomlctl/tests/plan_emit.rs`: `reproduce_units_since_launch_filters` now has a finished reproduce run between two implement runs, two implement runs after it (the reported failure), an abandoned reproduce run, no reproduce run, and a counted run with no task list followed by one that has it.

The copied filter is two conditions on a run: its step, and that it finished.
