Status: done — `plan next` sends a surface milestone through `before`, `look` and `change` to the commit, and `plan checkpoint` counts its critic rounds as `surface_rounds`

```toml run-note
files_touched = [
  "tomlctl/src/plan/next.rs",
  "tomlctl/src/plan/checkpoint.rs",
  "tomlctl/tests/plan_next.rs",
  "tomlctl/tests/plan_checkpoint.rs",
  "claude/skills/tomlctl/references/plan-next.md",
]

[[deviations]]
what = "a row counts as minted for the newest look when its reason opens `look <id> round ` and it was added at or after that look; its round number is not compared"
why = "the number counts looks that asked for a change, so the row of a look that only keeps the old screen has no settled number; the time tells the newest look's rows from an earlier one's in every case"

[[deviations]]
what = "a landing is also stale when a row of the milestone was added after it"
why = "a milestone with no gate has no gate run to be older than; with a gate, an added row already owes a new run"

[[deviations]]
what = "`surface_rounds` is printed only for a milestone with surfaces"
why = "the constraint keeps the answers for other milestones as they are, and existing tests compare the whole object"

[[deviations]]
what = "`before` holds for any pending row while its run is unsettled, even when an implement run was already launched"
why = "the constraint lets only an `ok` or skipped run settle the step; dropping the step once a run was launched was the alternative, and it would pass over a missing capture in silence"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 17"
result = "pass"
```

## What changed

- `next.rs`: the step `before`, where `launch` would otherwise be the answer, and after a passed gate the steps `change` and `look`, decided in `look_step`. Milestones without surfaces reach none of them.
- `checkpoint.rs`: `surface_rounds` reads the names of the notes in the flow's run notes folder. A name counts only when `SurfacePaths::note` gives that same path back, so the format stays in `surface_round.rs`. The `directions` round is left out.
- `plan-next.md`: the three steps and the new key.
- Tests: `surface_step_*`, `surface_keep_old_*` and `surface_rounds_*`.

## For the rows that read this

- If a launch went ahead with no settled `before` run, `plan next` still answers `before` while a row is pending. The tree then no longer shows today's screen, so skip the run with a reason rather than capture it.
- The rows a look asks for, the one that brings the old screen back included, need a reason opening `look <id> round <n>: `, or the step stays `change`. They are best minted in one call: one such row is enough to move the step on.
- `next.rs` names no round, so it does not import `surface_round`. It holds the reason's opening words itself, as `rounds_opened_by` does.
- With one surface called `x` and another called `x-change` or `x-after`, a note's name can fit both; it is then counted once, for the longer id.
