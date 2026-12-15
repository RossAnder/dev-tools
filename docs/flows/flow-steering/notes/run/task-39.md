Status: done — the plan verb indexes, the drop exemptions and the backlog and review rows now match the code

```toml run-note
files_touched = [
  "claude/skills/tomlctl/references/plan.md",
  "claude/skills/tomlctl/SKILL.md",
  "tomlctl/README.md",
  "claude/skills/tomlctl/references/capabilities.md",
]

[[deviations]]
what = "F207: only the `deferred_milestones` sentence was added; no second `milestones` table row"
why = "The digest table already held a `milestones[]` row from an earlier task in this milestone. It matches `digest` in `plan/view.rs`, which now also leaves out a dropped milestone, so the finding's proposed row would have duplicated it and been less exact."
means = "the finding's edit text"

[[tangential]]
kind = "debt"
area = "claude/skills/tomlctl/SKILL.md"
summary = "The quick-reference plan row omits `plan close`, `task-check`, `progress` and `drain`"
why = "A reader picking a verb from that row does not learn these exist; the README synopsis lists them"
proposal = "Add the four verbs to the row, in the README synopsis order"

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 39"
result = "pass"
```

## What changed

- `references/plan.md`: `plan checkpoint` and `plan milestone drop` are in the intro, the contents list
  and the read and write verb lists. The `plan close` text counts `dropped` as finished. The check
  classes open with what a dropped milestone and its removed rows and files are exempt from. The
  digest's `open_items` row gives the shape of `deferred_milestones`. The file is 582 lines, under the
  600 ceiling.
- `SKILL.md`: both verbs are in the plan row and the reference lines, and the batch triage label names
  take and park.
- `tomlctl/README.md`: `checkpoint` is in the plan synopsis, and the `plan_close`, `review_unreviewed`,
  `backlog check`, `next`, `triage --ndjson`, `compact` and `backlog_edit` texts are corrected.
- `references/capabilities.md`: `review_unreviewed` describes the `--unreviewed` flag.

## Checked against the code

Read after the tasks this one needs were done; each finding still held, apart from the half of F207
above.

- `plan/close.rs` (`refuse_unfinished`), `plan/view.rs` (`digest`, `with_purpose`, `open_items`) and
  `plan/check.rs` (`row_known`, `contract_findings`, `decision_finding`, `not_planned`,
  `milestone_findings`, the UI and ordering findings, and `without_dropped` for the `serves` class).
- `backlog/next.rs` (`select`), `backlog/compact.rs`, `backlog/triage.rs` (`MODE_KEYS`), the
  `backlog check` flags, the editable rows of `backlog/fields.rs`, and the `--unreviewed` flag in
  `review/runs.rs`.

The milestone's reproduce check is the gate's and was not run here.
