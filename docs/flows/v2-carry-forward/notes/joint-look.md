Verdict: The verbs can already merge, reshape and drop several unrun milestones, one call at a time, but no step looks at them together, nothing records the direction agreed, and no verb moves a stored milestone later; put the one look at the head of elaboration (before `claude/skills/plan-engine/references/elaborate.md:123`) and have checkpoint step 4 use it, and in a new plan ask "could something here be extended" at Directions (`claude/skills/plan-engine/references/write-and-prove.md:11`), because the shape is already agreed at Open's read-back (`claude/skills/plan-engine/references/open-and-challenge.md:83`)

```toml sources
read_at = "396e04bf75f017702c2bc12bc04cfa5622af8fca"
dirty = ["docs/flows/v2-carry-forward/brief.md"]

[[source]]
path = "tomlctl/src/plan/checkpoint.rs"
line = 94
claim = "remaining holds every unfinished milestone with id, state, goal, serves and support, and no rows, order or defer reason"

[[source]]
path = "tomlctl/src/plan/drop.rs"
line = 61
claim = "a drop removes the milestone's rows and keeps its record; it carries no goal, gate, criterion or surface to another milestone"

[[source]]
path = "tomlctl/src/plan/drop.rs"
line = 155
claim = "a milestone waiting on the dropped one takes over what that one waited on"

[[source]]
path = "tomlctl/src/plan/milestone.rs"
line = 511
claim = "an after id must name a milestone stored earlier"

[[source]]
path = "tomlctl/src/plan/milestone.rs"
line = 565
claim = "before places only a milestone being added"

[[source]]
path = "tomlctl/src/tasks/remove.rs"
line = 177
claim = "a drop is refused while another milestone's row needs, couples to or has a premise after one of its rows"

[[source]]
path = "tomlctl/src/plan/stage.rs"
line = 109
claim = "only elaborate, cold-read, checkpoint and survey steps are exempt from blocking a run after approval"

[[source]]
path = "claude/skills/tomlctl/references/tasks-write.md"
line = 130
claim = "a task can be moved to another milestone, a deferred or empty one included"

[[source]]
path = "claude/skills/tomlctl/references/plan-store.md"
line = 317
claim = "a run's step is a free-form name"

[[source]]
path = "claude/skills/implement-engine/references/checkpoint.md"
line = 25
claim = "a small smooth milestone gets no checkpoint offer"

[[source]]
path = "claude/skills/implement-engine/references/checkpoint.md"
line = 96
claim = "step 4 asks one question per remaining milestone, four to a round"

[[source]]
path = "claude/skills/implement-engine/references/checkpoint.md"
line = 105
claim = "a keep is recorded nowhere"

[[source]]
path = "claude/skills/plan-engine/references/elaborate.md"
line = 123
claim = "the elaborate run is recorded for one milestone before anything is read"

[[source]]
path = "claude/skills/plan-engine/references/elaborate.md"
line = 196
claim = "a wrong milestone order is put to the user, with no verb named to change it"

[[source]]
path = "claude/skills/plan-engine/references/open-and-challenge.md"
line = 83
claim = "the first read-back names the screens and commands the user will meet, before Investigate"

[[source]]
path = "claude/skills/plan-engine/references/open-and-challenge.md"
line = 227
claim = "the challenger is given the success criteria as the future state"

[[source]]
path = "claude/agents/plan-challenger.md"
line = 27
claim = "the challenger judges the structure of the code for that future state, not whether the feature should be an extension"

[[source]]
path = "claude/skills/plan-engine/references/write-and-prove.md"
line = 11
claim = "directions must differ in approach; none has to extend what exists"

[[source]]
path = "claude/skills/plan-engine/references/write-and-prove.md"
line = 65
claim = "What belongs tests a milestone against the brief only"

[[source]]
path = "claude/skills/plan-engine/references/write-and-prove.md"
line = 77
claim = "a deferred milestone gets an after edge on each milestone its elaboration may read, and no verb reorders milestones"

[[source]]
path = "claude/skills/plan-engine/references/write-and-prove.md"
line = 245
claim = "precedent, the code a task builds on, is asked per task at Write"

[[source]]
path = "claude/skills/plan-engine/references/ui-directions.md"
line = 96
claim = "reused, extended or new is asked of the parts of a surface"

[[source]]
path = "docs/flows/v2-carry-forward/brief.md"
claim = "S10, S11 and S14, which this answer is measured against"
```

## Answer

1. **Seeing them together: possible, unassembled.** `plan checkpoint --rows remaining` gives goals and criteria; `tasks list --where-in milestone=...` gives rows and files; `items list ... --array milestones` gives order and defer reasons. None says what the app already has nearby.
2. **Merge**: move the rows, update the kept milestone's goal, criteria and gates, then drop the emptied one. Dropping first deletes the rows.
3. **Reshape**: `--defer` sends one back. **Drop**: one verb, refused if work started or another milestone's row depends on it.
4. **Reorder**: running one earlier is an `--after` edit. Making one wait for a milestone stored after it is refused; the way round is a new milestone in the right place, its rows moved, the old one dropped.
5. **Missing**: a joint step, a record of what was agreed and when, a test for "nothing has changed", and a list of what exists. New verbs are a convenience, not a need.
6. **Where it belongs**: at the head of elaboration, before the `elaborate:<id>` run is recorded, since all later detailing passes there and the look may merge that milestone away. A checkpoint may never be offered, or be declined.
7. **Checkpoints**: step 4 should run the same look in place of its question per milestone. A look agreed there then lets the next elaboration pass without a stop.
8. **New plan**: the shape is agreed at Open's read-back, before any investigation, and set when Design cuts milestones. The first reuse question comes at Write, per task and per file.
9. **So ask at Directions**: require one direction that extends what exists, and name each new page, service or table in the second read-back. Keep Open's read-back to outcomes.
10. **Left for Design**: whether a milestone merely landing counts as "changed". If it does, every elaboration stops.

## Findings

- **Library/API or file**: `claude/skills/plan-engine/references/elaborate.md:123`, "Record the run before any write"; `claude/skills/implement-engine/references/checkpoint.md:94`, step 4
- **Source**: both files read in full; `claude/skills/implement-engine/references/checkpoint.md:25`, `:37`, `:96`, `:105`
- **Evidence-grade**: high for the present steps, medium for the placement
- **Finding**: needs-plan: write the joint look once, enter it at the head of elaboration, and have checkpoint step 4 use the same text.
- **Details**: `/plan --elaborate` and `--add-milestone` both pass through elaborate.md section 1 and need no checkpoint. Step 4 is reached only after an offer, a yes, a review and its fixes, and then asks per milestone. The look should leave out milestones that are `started`, `unstamped` or `elaborating`, as step 4 does now.
- **Counter**: If the user wants the look only at checkpoints, step 4 alone would do, but an elaboration started without one would skip it.
- **Impact on plan / report**: S10 becomes one shared page with two entry points, and step 4's per-milestone questions go, so the stops do not add up.

- **Library/API or file**: `tomlctl/src/plan/milestone.rs:511`, `check_after`; `:565`, `before_slot`
- **Source**: code, and a scratch store run with the installed `tomlctl`: `--after F` on a milestone stored before F printed "names no milestone stored before `D`"
- **Evidence-grade**: high
- **Finding**: A stored milestone cannot be made to wait for one stored after it; add, move and drop gets there but uses up an id.
- **Details**: In the scratch store, `milestone add --id D2 --after F --before G`, a `set.milestone` update of the rows and a drop of D gave the wanted order, and `tasks check` was clean. A row that needs a row of a later milestone is reported as `milestone/invalid-cut`. `elaborate.md:196` stops on a wrong order but names no way to change it.
- **Counter**: A flag on `plan milestone update` that moves a stored row would remove the need; none is in its flag table.
- **Impact on plan / report**: Write the workaround into the joint look first. Add a verb only if reordering proves common (S14).

- **Library/API or file**: `tomlctl/src/plan/drop.rs:61`, `run`; `tomlctl/src/plan/drop.rs:155`, `hand_on`
- **Source**: code, and the same scratch store, audited
- **Evidence-grade**: high
- **Finding**: A merge is several separate writes in a fixed order, and a drop carries nothing over but the waiting order.
- **Details**: Rows moved by `tasks update --ndjson` with `set.milestone` and a `reason`, then a drop, left the later milestone waiting on the merged one. The dropped milestone's criteria and gates stayed on its own record. Surfaces, decisions' `binds` and the milestone's section of `design/direction.md` also have to be moved by hand.
- **Counter**: A single verb doing all of this in one lock would make the order harmless; none exists.
- **Impact on plan / report**: The look's page must give the order: move rows, update the kept milestone, drop, then `tasks check`.

- **Library/API or file**: `claude/skills/implement-engine/references/checkpoint.md:105`; `tomlctl/src/plan/stage.rs:109`, `is_milestone_scoped`
- **Source**: both read; `plan-store.md:317`; a `--where-gt at=<time>` read of `[[changes]]` on a real store returned only later rows
- **Evidence-grade**: high for what exists, medium for the proposal
- **Finding**: Nothing says when the direction was last agreed. A decision holding the user's words plus a run row holding the time would, with no new store key.
- **Details**: Start and finish the run row in one turn after the answer, as Surface does: an open step of a new name blocks a run in another session. "Changed" can then be read from later `[[changes]]` rows on the remaining milestones, the brief, and what landed or was raised since. `needs` and `after` edits must be ignored, since the engine makes them itself.
- **Counter**: If Design wants the stop after every landed milestone, the time alone is enough and no comparison is needed.
- **Impact on plan / report**: S10's "no stop when nothing has changed" needs this record and a written meaning of "changed".

- **Library/API or file**: `claude/skills/plan-engine/references/open-and-challenge.md:83`; `claude/skills/plan-engine/references/write-and-prove.md:11`, `:65`, `:245`; `claude/agents/plan-challenger.md:27`
- **Source**: the files read; searches of the plan engine and its agents for "existing page", "new page", "new service" and "already has" found no such question
- **Evidence-grade**: high for the absence of the question, medium for the placement
- **Finding**: No step asks whether a feature could extend what exists; the nearest questions come later and are about files and parts.
- **Details**: Open's read-back names screens before anyone has looked. The challenger takes the criteria as given, and "What belongs" tests only against the brief. `precedent` (`:245`) is per task, and `ui-directions.md:96` asks about parts of a surface already assumed. Directions is the first point where the investigation is in and no milestone is cut.
- **Counter**: A planner may raise it unprompted in Directions; nothing requires it.
- **Impact on plan / report**: S11 goes into Directions and the second read-back, fed by a lens or a planner's read of what exists. The joint look asks the same question for later work.

- **Library/API or file**: a private project's flow, milestones deferred at approval (no path, by the sources rule)
- **Source**: its task and plan stores, read on 2026-12-28 with `tomlctl items list`, `tasks list` and `plan checkpoint`
- **Evidence-grade**: high for the counts, medium for the cause
- **Finding**: Three finished checkpoints changed the shape of none of the five deferred milestones; the only goal edits made two of them larger.
- **Details**: The audit trail holds 31 changes to those milestones' nine tasks, all to `needs`. No milestone was reshaped or dropped. The five wait on each other in a line only through `after`: no task of one needs a task of another, so that order can be changed freely. One of them had a new page's files in its task at approval.
- **Counter**: A keep leaves no record, so the stores cannot show whether the user weighed a change and chose not to make it.
- **Impact on plan / report**: Supports one look over several questions. The first test can merge or bring forward any of the five without breaking a task dependency.

Coverage: read in full: `checkpoint.md`, `elaborate.md`, `plan-milestone.md`, both engines' `SKILL.md`, `drop.rs`, `schedule.rs`. Read in part: `open-and-challenge.md`, `write-and-prove.md` (sections 1 and 2, parts of 3), `ui-directions.md`, `approve.md`, `finish.md`, `plan-next.md`, `plan-challenger.md`, `checkpoint.rs`, `milestone.rs`, `milestones.rs`, `stage.rs`, `remove.rs`. Checks: a scratch flow outside the repository for merge, reorder, drop and a free step name; read-only reads of a private project's stores. Not tested: moving surfaces between milestones, and an open run of a new step name on an approved plan (read from `stage.rs` and `next.rs` only). Ruled out: a look inside checkpoints only (they can be skipped); a merge verb as a precondition (the present verbs reach the same state). No source outside the repositories was needed.
