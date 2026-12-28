Status: done — the engine pages rely on the drop's own reopening, and the duplicate check goes by what a review already found

```toml run-note
files_touched = ["claude/skills/implement-engine/references/area-cleanup.md", "claude/skills/implement-engine/references/checkpoint.md", "claude/skills/plan-engine/references/elaborate.md", "claude/skills/implement-engine/references/duplicate-check.md", "claude/skills/implement-engine/references/report.md"]

[[deviations]]
what = "A finding is linked to a fix row only when `review schedule <finding> --dry-run` lists it under `scheduled`"
why = "`review schedule` refuses a large finding or one blocked on a decision, evidence or a trial, so a row linked first would leave its finding open after the fix landed. The alternative, scheduling without asking first, finds this out only after the row is written"
means = "after `tasks add-many`, run `review schedule <ids>`"

[[deviations]]
what = "On a cleanup milestone, a row whose finding still reproduces is taken out, and `review reconcile` then returns its finding to `open`"
why = "Cleanup milestones held no apply row before. Without this, two reproduce rounds could hold one open, and a removed row would leave its finding `scheduled`. It follows the existing rule that a cleanup row in trouble is taken out at once"
means = "none named"

[[deviations]]
what = "The findings read in area-cleanup.md section 3 also selects `instances`"
why = "Both users of the read must see every site a finding names, and `file` and `line` give only the first"
means = "the two reads of area-cleanup.md section 3 as they stood"

[[provides]]
symbol = "A row that fixes a finding"
path = "claude/skills/implement-engine/references/duplicate-check.md"
use = "when and how a duplicate check's fix row closes a review finding the user left unpicked"
changed = ""

[[reuse]]
need = "the rule on a review finding the user has answered"
found = "claude/skills/implement-engine/references/area-cleanup.md section 3"
did = "extended"

[[reuse]]
need = "the milestone-wide reproduce-status accept check"
found = "claude/skills/implement-engine/references/apply-rows.md, Reproduce fix tasks"
did = "called"

[[reuse]]
need = "returning a finding to open after its row is removed"
found = "tomlctl review reconcile"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 130"
result = "pass"

[[checks]]
command = "bash scripts/verify-shared-blocks.sh"
result = "pass"
```

## What changed

- `area-cleanup.md`: section 5 drops the milestone without noting its items first, takes only the `cleanup` tag off what the drop reopened, and reopens by hand only what is under `warnings`. Where rows are removed first, section 6 step 3 runs before each removal. Section 4 says its rows carry no finding link. Section 6 covers a row that fixes a finding.
- `checkpoint.md`: the per-item link check and the reopen command are gone; the drop's `reopened` and `warnings` are used instead, for a drop and for a move to the backlog.
- `elaborate.md`: the link check and the reopen command for a `tasks remove` are written out, with a read of the row's own link before the removal deletes it.
- `duplicate-check.md`: section 1 adds the review's duplication findings to the places to look. Section 2 leaves an answered finding alone, by link to area-cleanup.md, and says when a fix row closes an unanswered one, with its link, its accept check and the reproduce check that follows. Section 5 looks for the findings again and tells the check's own `scheduled` findings from the user's answers.
- `report.md`: the debrief names each finding closed this way, and each one left open with the site that is left.

The code of `plan next` and `review schedule` was read to confirm the sequence: a finding already linked to an uncommitted row is reported `linked` and no row is minted, and a newly linked finding makes `plan next` name `reproduce` on a milestone that held no apply row before. The sequence was not run end to end. The milestone's `reproduce-status` accept check belongs to the gate and was not run here.
