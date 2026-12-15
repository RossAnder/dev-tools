Status: done — the backlog id, `plan next` checkpoint, snapshot milestone and row deletion texts now match the code

```toml run-note
files_touched = [
  "tomlctl/README.md",
  "claude/skills/tomlctl/references/capabilities.md",
  "claude/skills/tomlctl/references/tasks-store.md",
  "claude/skills/tomlctl/references/tasks-write.md",
  "claude/skills/flow-contract-task-store/SKILL.md",
]

[[deviations]]
what = "F210: the task-store SKILL.md `id_high_water` field row and bullet also name `plan milestone drop`"
why = "Both named only `remove` as raising the mark, the same error the finding corrects in the `id_high_water` row of tasks-store.md; leaving them would have made the skill contradict its reference page."
means = "the finding's edit text, which names only the `remove` sentence in that file"

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 40"
result = "pass"
```

## What changed

- `tomlctl/README.md`: the id bullet under the dedup fingerprint describes widening up to 16 digits and
  past a taken id; the `plan_checkpoint` row says what `plan next` holds under `checkpoint`; the
  `tasks_remove` row names both verbs that delete rows.
- `references/capabilities.md`: the same `plan_checkpoint` text.
- `references/tasks-store.md`: the snapshot `milestones` row lists `serves` and `support`; the frozen
  contract and the `id_high_water` row name both deleting verbs.
- `references/tasks-write.md` and the task-store `SKILL.md`: `remove` is no longer called the only way a
  row leaves the store.

## Checked against the code

Each finding still held once the tasks this one needs were done.

- `ID_WIDTHS`, `mint_id` and `derive_id` in `tomlctl/src/backlog/ids.rs`. The earlier task's change there
  added `position_to_fold` and left `position_of` and the widening as they were.
- `open_checkpoint` in `tomlctl/src/plan/next.rs`.
- `milestone_json` in `tomlctl/src/tasks/snapshot.rs`, which adds `serves` and `support` only when they
  hold something.
- `retire_milestone` and `retire` in `tomlctl/src/tasks/remove.rs`: a milestone drop retires each row
  through the same path as `tasks remove`, so the side tables and the id mark behave alike.

`tasks-write.md` was listed both in this task's files and among its siblings' files. The other task
holding it was still pending and depends on this one, so no concurrent edit was possible.

The milestone's reproduce check is the gate's and was not run here.
