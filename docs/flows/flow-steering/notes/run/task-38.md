Status: done — all ten reference corrections and the refused-target message are in place

```toml run-note
files_touched = [
  "claude/skills/tomlctl/references/backlog.md",
  "claude/skills/tomlctl/references/plan-engine.md",
  "claude/skills/tomlctl/references/plan.md",
  "tomlctl/README.md",
  "tomlctl/src/backlog/triage.rs",
]

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 38"
result = "pass"
```

## What changed

- `backlog.md`: `focus` joins the write-bundle list, `get` and `next` the read-bundle list; `--touching`
  is marked repeatable with its matching rule, after the refusal text an earlier task added to that row;
  the `add-many` text says which `rows` entry holds `fingerprint` and which `seen_count`; the Set-by
  table names `bump` and `seen` for `tags` and `evidence`; the refused-target remedy names
  `/plan --from <ids>`.
- `triage.rs`: the not-found message of `promotion_target` gives the same remedy. The earlier change to
  `Transition::from_cli` in this file does not touch that function, so the finding still held.
- `plan-engine.md`: the open-run exception covers `checkpoint:<id>`; the `plan next` example and the
  not-yet-approved paragraph carry `checkpoint`; the `plan checkpoint` row lists `decisions` and
  describes `questions`; the schedule table opens with `dropped`, which also counts as finished upstream.
- `plan.md`: the `milestones` row of `plan gate` lists `dropped`.
- `README.md`: the `milestone_schedule` row names `checkpoint:<id>`.

`plan-engine.md` was at the 600-line ceiling, so the last two lines of the paragraph on the schedule's pick
were joined to make room for the new table row. The file is still at exactly 600 lines, so a later edit
that adds a line must save one.

The wording was checked against `is_milestone_scoped`, the milestone states in `tasks/milestones.rs`,
`plan/checkpoint.rs`, `plan/next.rs`, `backlog/query.rs`, `backlog/add.rs` and the `backlog` flag types.
The reproduce check is the gate's and was not run here.
