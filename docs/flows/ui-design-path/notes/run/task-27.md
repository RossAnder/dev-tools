Status: done — the planner's half of the UI path is written, from judging which milestones are UI to the rows; no live launch has been made from it yet

```toml run-note
files_touched = ["claude/skills/plan-engine/references/ui-directions.md"]

[[deviations]]
what = "the user is told which milestones are UI and is not asked whether the list stands"
why = "ui-layout.md asks it as a question, which would be a stop beyond the two looks the plan allows; a milestone the user moves is still judged their way"

[[deviations]]
what = "today's screen is captured inside one of the direction trees, not in the main tree"
why = "an elaboration may run while another session edits the main tree; a direction's tree holds the committed screen. The cost is that uncommitted work never shows in today's screen, as it never shows in a direction"

[[deviations]]
what = "the step records no run row for its Workflow, and re-entry reads the store and the disk"
why = "`plan next` lists every open run that is not elaborate, cold-read or checkpoint as something to settle, so an open row would hold up an /implement in another session. The alternative was a row named directions:<id>, which needs a change in tomlctl"

[[deviations]]
what = "the look decision is recorded after the answer and not before the question"
why = "the draft surface record, the directions and the critique already carry the open question over a dead session, and the decision binds a picture that is copied only after the pick"

[[deviations]]
what = "a surface whose arrangement the user has already decided gets no directions, and one whose directions all failed goes to the stop without any"
why = "the detail does not cover either; the first follows ui-layout.md, and the second avoids another stop, since a surface's `direction` is optional"

[[deviations]]
what = "the question on a surface may offer to keep today's screen, which takes the surface out of the milestone"
why = "the critic compares the directions with today's screen and may prefer it, and the detail names no way to act on that"

[[tangential]]
kind = "debt"
area = "tomlctl/src/plan/stage.rs"
summary = "A run of the ui-directions Workflow cannot be recorded without holding up /implement in another session"
why = "is_milestone_scoped knows elaborate, cold-read and checkpoint only, so the launch leaves no run id, no duration and no trace in the plan's runs"
proposal = "Add a directions: prefix to is_milestone_scoped, then have ui-directions.md record plan run start and finish"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 27"
result = "pass"
```

## What changed

- `claude/skills/plan-engine/references/ui-directions.md` (new): where a surface stands on re-entry, the thirteen steps from the UI call to the rows, and drawing again.

## What was tried by hand

In a scratch repository, since deleted:

- The three TOML examples were taken from the file and given to `plan surface set`, `plan decide --new` and `plan decide`. All were accepted.
- `gate base add --at --rev`, the `cp -a --reflink=auto` of a dependency folder, the `find` for links that lead back, and `gate base remove`. The planted link was found, and the source folder was intact after the removal.
- `plan page --kind directions` refuses when no direction is drawn, and `plan surface remove` takes the flags as written.

## Not checked

- No live launch: neither the Workflow nor its agents were started, and the stop was not tried on a user.
- `cp --reflink` and `find -lname` are the GNU forms. macOS has no such `cp` flag.

## For the work beside this one

- The engine's Workflow rule tells the planner to record `plan run start` after every launch. This step must not, for the reason above, so the rule needs that exception where it names `ui-directions`.
- The capture-config decision that opens `UI to capture:` is still read here, under that same opening.
- The elaboration's commit list has to take the critic's notes under `notes/run/` and the design session's files, which the reference names.
