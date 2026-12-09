Status: done — `plan milestone add --before <id>` stores the new milestone ahead of the named one and adds it to that milestone's `after`

```toml run-note
files_touched = [
  "tomlctl/src/plan/milestone.rs",
  "tomlctl/src/cli/types/plan.rs",
  "tomlctl/tests/plan_milestone.rs",
  "claude/skills/tomlctl/references/plan-milestone.md",
]

[[deviations]]
what = "A named milestone with a checkpoint but no [[milestones]] row is accepted; the new spec row is appended and patch_milestone then creates the named milestone's row after it"
why = "patch_milestone already creates a missing milestones row, the same way milestone update does, so the relative order still holds and no separate path is needed"
means = ""

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 15"
result = "pass"
```

## What changed

An earlier attempt had already written all of the edits when this run started, and the row was still `pending`. I checked those edits against the spec, kept them unchanged, and ran the task check.

- `tomlctl/src/plan/milestone.rs`: the new `before_slot` refuses a `--before` id that has no stored checkpoint, or that names a milestone whose rows are all `done` with a `commit` stamp. Otherwise it returns where the named milestone sits in `[[checkpoints]]` and in `[[milestones]]`. `add` refuses a `--before` naming the milestone being added. It inserts the new checkpoint and spec rows directly ahead of the named milestone and then runs `check_after` against the new position, so `--after` still means what it did. Last, it appends the new id to the named milestone's `after` through `patch_milestone`. That function runs the same `check_after` rule and, on an audited store, writes the `field = "after"` changes row with the call's `--reason`.
- `tomlctl/src/cli/types/plan.rs`: adds the `--before <ID>` arg to `PlanMilestoneAddArgs`. The `--transcript-dir` and help-text edits in the same diff belong to another task, which I did not touch.
- `tomlctl/tests/plan_milestone.rs`: three tests whose names match the accept filter `plan_milestone::.*before`:
  - the store order and the `emit schedule` dependency for B's `on` list;
  - unknown, committed and self-naming targets, each refused with nothing written;
  - the audited store's `after` changes row.
- `claude/skills/tomlctl/references/plan-milestone.md`: the synopsis and a flag-table row for `--before`.

The task check passed all 6 of its checks, including the accept check.
