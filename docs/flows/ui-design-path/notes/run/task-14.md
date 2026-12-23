Status: done — `plan check` refuses a surface with no builder, no states or an unconfirmed must-have, and warns about its must-haves, parts, passages and a missing design home

```toml run-note
files_touched = [
  "tomlctl/src/plan/check.rs",
  "tomlctl/src/plan/check/surfaces.rs",
  "tomlctl/tests/plan_check.rs",
  "claude/skills/tomlctl/references/plan.md",
]

[[deviations]]
what = "a look decision is a decision of class `look`, and it binds the building row by the row's id"
why = "`look` is the decision class the planner already records a pick under. Taking any decision of the user's would let an unrelated one hide a must-have nobody confirmed; a decision bound only to a file is not bound to the row"

[[deviations]]
what = "a vetoed look decision counts as the user's word"
why = "when the user picks another option the record is set to vetoed and its text rewritten to the user's own answer"

[[deviations]]
what = "`plan/surface-must-have-unconfirmed` is not raised while no row builds the surface"
why = "there is no row a decision could bind. Outside a deferred milestone `plan/surface-unbuilt` already refuses the plan, and in a deferred one the building row does not exist yet"

[[deviations]]
what = "a row minted for a change is recognised through `rounds_opened_by`, which wants the whole form `look <id> round <n>: ` with a number"
why = "it is the one reader of that reason, so the check and the builder's view cannot disagree; a malformed reason counts as a second builder and is reported"

[[deviations]]
what = "a design declaration or document that cannot be read is one `plan/design-home-missing` finding naming no row; `plan/surface-passage-dead` also covers a name that opens several passages"
why = "the capture config's malformed case is handled the same way, and a builder's view refuses an ambiguous name as it does an unknown one"

[[deviations]]
what = "a milestone whose every row is committed raises neither `plan/design-home-missing` nor `plan/surface-passage-dead`"
why = "both read the project as it is today, so a later edit of the design document would warn for ever about finished work"

[[deviations]]
what = "a few introductory lines of plan.md were tightened"
why = "the new class rows took the file over the 600-line limit of the reference files"

[[tangential]]
kind = "debt"
area = "claude/skills/tomlctl/references/plan.md"
summary = "the reference stands a few lines under its 600-line limit"
why = "every new check class needs a row in it, so the next tasks that add to the file will hit the limit"
proposal = "move the check classes to a reference of their own and point `PLAN_DOCUMENTED` in the finding-class test at it"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 14"
result = "pass"
```

## What changed

- `tomlctl/src/plan/check/surfaces.rs` (new) holds the eight classes. Errors: `plan/surface-unbuilt`, `plan/surface-unknown`, `plan/surface-must-have-unconfirmed`, `plan/surface-no-states`. Warnings: `plan/surface-many-must-haves`, `plan/surface-part-no-why`, `plan/surface-passage-dead`, `plan/design-home-missing`. A dropped milestone holding no row raises none, and `plan/surface-unbuilt` is silent on a deferred one.
- `tomlctl/src/plan/check.rs` runs them. The ui-controls, ui-describe and ui-accept classes skip a milestone holding surfaces; `plan/ui-capture-missing` and `plan/ui-milestone-no-states` count surfaces as states. The two `look` classes are untouched.
- `tomlctl/tests/plan_check.rs` has 15 new `surface_` tests: a sound plan, each class broken on its own, the change rows, the draft in a deferred milestone, the dropped and the committed milestone, and a `look` entry beside surfaces.
- `claude/skills/tomlctl/references/plan.md` has a row per class and the changed meaning of the older ones.

## For the tasks that build on this

- The planner has to record each surface's pick with `class = "look"` and the building row's id in `binds`, or the plan is refused.
- `plan/surface-unbuilt` first applies to a deferred milestone at the check that follows its flip to elaborated.
- Earlier runs of the task check met another task's unfinished edit in `tomlctl/src/plan/schema.rs`; the last run passed whole.
