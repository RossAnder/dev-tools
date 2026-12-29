Status: done — a risky later milestone gets a small review of its own between its cold read and its probes

```toml run-note
files_touched = [
  "claude/skills/review-engine/references/plan-flow-after.md",
  "claude/skills/review-engine/references/plan-flow.md",
  "claude/workflows/plan-review.js",
  "claude/skills/plan-engine/references/elaborate.md",
  "claude/agents/plan-review-lead.md",
  "claude/skills/plan-engine/references/approve.md",
  "claude/workflows/tests/harness.test.mjs",
]

[[deviations]]
what = "An edit a small review calls for outside the milestone's own rows, such as a contract, is asked of the user"
why = "The detail lets the planner edit the milestone's own rows and names four things that are the user's; it does not say who settles the rest. The rule for an approved flow already gives every other edit to the user"
means = ""

[[deviations]]
what = "The listings that find the plan's review and its re-check filter with `--where-missing recheck_milestone`, beside the words that say why"
why = "A filter in the command cannot be forgotten by its reader, and it leaves out nothing else"
means = ""

[[deviations]]
what = "The listing for a resumed elaboration has no `--open`"
why = "The same call then shows a small review that already finished, so a resume does not run it twice"
means = ""

[[provides]]
symbol = "14. A small review of one milestone"
path = "claude/skills/review-engine/references/plan-flow-after.md"
use = "how to start, launch, triage and close a review of one deferred milestone"
changed = ""

[[provides]]
symbol = "The small review"
path = "claude/skills/plan-engine/references/elaborate.md"
use = "which later milestones get a small review, and when"
changed = ""

[[provides]]
symbol = "plan-review mode milestone"
path = "claude/workflows/plan-review.js"
use = "review the records tied to one milestone, with a survey of its own"
changed = "a re-check refused for its depth now reads `recheck mode runs at depth quick`"

[[reuse]]
need = "a review of one milestone"
found = "claude/workflows/plan-review.js, its full and recheck modes"
did = "extended"

[[reuse]]
need = "how the lead composes from targets"
found = "claude/agents/plan-review-lead.md, step 5 of compose"
did = "extended"

[[reuse]]
need = "how the planner makes edits itself"
found = "claude/skills/plan-engine/references/cold-read.md, Apply the results"
did = "followed"

[[reuse]]
need = "arguments for a targeted run in the workflow tests"
found = "claude/workflows/tests/harness.test.mjs recheckArgs"
did = "called"

[[tangential]]
kind = "defect"
area = "tomlctl/src/review/stats.rs"
summary = "`review stats --plan-outcomes` is documented to count a dismissed tiered finding of a run started after approval as a user's veto, and in a small review the planner dismisses such findings itself"
why = "The veto rate would then count refusals the user never made"
proposal = "Leave runs with `recheck_milestone` out of the veto rate, or count their dismissals apart"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 25"
result = "pass"
```

## What changed

- `plan-review.js`: a third mode, `milestone`. It surveys and runs the baselines as `full` does, hands the lead its targets beside them, takes only depth `quick` with targets, and allows only the one escalation probe cell as a follow-up. `SCRIPT_VERSION` is 6.
- `harness.test.mjs`: one case runs the mode, with an allowed and a refused follow-up; another shows its refusal with no targets or another depth.
- `plan-review-lead.md`: names the mode, and its step on `recheck` holds for both, with a waiver reason for each. `handover:` targets now count among those that keep a lens cell, since a milestone's targets can hold them.
- `plan-flow-after.md`: section 14 holds the small review. Sections 10, 12 and 13 leave it out of the plan's review, except its edits from the approved-flow rule, and leave its open run to its elaboration.
- `plan-flow.md`: its Contents section alone.
- `elaborate.md`: the part between 4c and 4d, the resume, the flip, the commit list and the close. The growth test counts rows with two commands, and a row retitled since approval is counted by its old ref too.
- `approve.md`: a small review is taken neither for the plan's review nor for its re-check, and a flow whose plan was never reviewed is offered no re-check.

A follow-up milestone added after approval always counts as grown, since all its rows were added since.

No small review has been run for real: the mode was shown only under the stubbed runtime of the workflow tests. The queries in the new text were run on this flow's own stores.
