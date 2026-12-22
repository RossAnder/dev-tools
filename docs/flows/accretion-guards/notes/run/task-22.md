Status: done — every Workflow agent label carries its subject where the script holds one, and each script announces its stage first

```toml run-note
files_touched = [
  "claude/workflows/implement-milestone.js",
  "claude/workflows/implement-visual.js",
  "claude/workflows/plan-investigate.js",
  "claude/workflows/plan-prove.js",
  "claude/workflows/plan-review.js",
  "claude/workflows/review-pipeline.js",
  "claude/workflows/tests/harness.test.mjs",
  "claude/workflows/tests/visual.test.mjs",
  "claude/skills/review-engine/SKILL.md",
  "claude/agents/plan-review-lead.md",
]

[[deviations]]
what = "plan-review's baselines label gains the baseline keys as its subject: `baselines x2 · tests, lint`"
why = "the script already holds the keys, so D12 allows it, and it makes plan-review a real user of the shared helper; the alternative, leaving the label bare, follows the detail's wording more closely but leaves the helper unused there"
means = "the detail's `plan-review as review-pipeline for the labels it builds`"

[[deviations]]
what = "a cold-read label for a single task reads `1 task`, not `1 tasks`"
why = "plain words; the spec's form is unchanged for every other count"
means = "the detail's `milestone <id> · <n> tasks`"

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 22"
result = "pass"
```

## What changed

- The six Workflow scripts: `agentLabel(id, subject)` joins the shared `workflow-base` block, which all six already carry, so `scripts/shared-blocks.toml` needed no edit. It collapses whitespace and cuts the subject to 60 characters, the ellipsis counted among them.
- Labels: a task shows its title, a lens its question, a cold-read milestone its task count, an inspector its states in name order, and a review cell its `lenses`. A cell without `lenses` keeps its old label, and a task without a title is `task <id> (<executor>)` as before. The inspector label drops its former `x<count>`, since the states replace it.
- Verify, panel, check, reverify and reproduce labels are unchanged: the cell return holds ids, kind, severity and route, and no summary.
- Stages: each script calls `phase` with its stage once its args are accepted, before its declared phases. No title was added to a `meta`. A refused launch announces nothing.
- `plan-review.js`: the lead's cell schema allows an optional `lenses` list, in both the compose return and the settle return's next wave.
- `claude/skills/review-engine/SKILL.md` and `claude/agents/plan-review-lead.md`: each cell carries as `lenses` the `concerns` that `review plan` printed for it.
- Tests: `label: ` tests cover each new form and the stage titles; two phase assertions and one responder that read a whole label were updated.

`SCRIPT_VERSION` values were left as they are, since no prompt or index shape changed.

## Not checked

Whether the Workflow runtime accepts a phase title that `meta` does not declare. The script lint accepts it and the tests only stub `phase`, so the first live launch is what shows it.

The `lenses` key reaches live plan reviews only once the edited `plan-review-lead` agent loads in a new session; until then those cells keep their old labels.
