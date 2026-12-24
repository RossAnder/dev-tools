Status: done — UI milestones are now planned by ui-directions.md, and one that already holds ui_states stays with ui-layout.md

```toml run-note
files_touched = [
  "claude/skills/plan-engine/SKILL.md",
  "claude/skills/plan-engine/references/write-and-prove.md",
  "claude/skills/plan-engine/references/elaborate.md",
  "claude/skills/plan-engine/references/open-and-challenge.md",
  "claude/skills/plan-engine/references/prove.md",
  "claude/agents/plan-cold-reader.md",
]

[[deviations]]
what = "the UI or not-UI call is recorded as a decision of class structure, where elaboration used class look"
why = "ui-directions.md reads a look decision that names a surface as the user's pick, so a call of the same class could make a resumed session skip the directions. Keeping look and forbidding surface names in it was the alternative, and is easier to get wrong"

[[deviations]]
what = "an elaboration that finds no capture command stops, leaves its milestone deferred and names --add-milestone for one before it"
why = "ui-directions.md defers a UI milestone until the command works, and the detail does not say what an elaboration already under way does then"

[[deviations]]
what = "elaboration's section 4a also has the planner check by eye that one row builds each surface"
why = "plan/surface-unbuilt is silent on a deferred milestone, so the error would otherwise first show after the flip, when the milestone can already be run"

[[deviations]]
what = "Surface again no longer takes how a surface looks as a candidate"
why = "it would ask about a look that the one stop on the directions settles, which is a stop more"

[[tangential]]
kind = "debt"
area = "claude/skills/plan-engine/references/approve.md"
summary = "Approval's first commit lists only the two flow directories, so its steps never reach the design document and .claude/design.toml that a design session wrote for the plan"
why = "The design-language skill leaves those files to the plan's own commit. write-and-prove.md now says to stage them there, but the step that commits does not repeat it, so they can be left behind uncommitted"
proposal = "Name the design session's files in approve.md, step 4, beside the list of what the first commit holds"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 28"
result = "pass"
```

## What changed

- `SKILL.md`: the Workflow rule gains `ui-directions`, which records no run row; the reference list names the new file first and keeps the old one for milestones that hold `ui_states`; the open-run rule gains `before:<id>`; re-entry points to the table that says where a surface stands; and a quick plan that turns out to hold a UI milestone goes on at `standard`.
- `write-and-prove.md`: the UI milestones paragraph, the handover paragraph, the design files, and the design, precedent and look-entry rules. A rule for the row that builds a surface points to section 13 of the new reference.
- `elaborate.md`: the UI call reads the store row first and forks on `ui_states`. The rows, the store check, the commit list and re-entry follow.
- `open-and-challenge.md`: the capture question tests for a `command` and not for the file; the open-run rule gains `before:<id>` in the same words as `SKILL.md`.
- `prove.md`: a table settles each surface finding and the UI warnings beside them. `plan/ui-milestone-no-states` stays raised after `--ui no`, since the check does not read that mark, so the table says to leave it standing.
- `plan-cold-reader.md`: reports a surface with no job, states or must-haves; an open layout choice counts only in a milestone that holds `ui_states`.

`ui-layout.md` was not edited.

## Not checked

No plan was authored through the new text, and no Workflow was launched from it.
