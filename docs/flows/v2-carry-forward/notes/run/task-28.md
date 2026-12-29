Status: done — premises rerun only when tomlctl says so, and pre-flight requires the five milestone C features

```toml run-note
files_touched = [
  "claude/skills/implement-engine/references/run-milestone.md",
  "claude/skills/implement-engine/references/replan.md",
  "claude/skills/implement-engine/references/drain.md",
  "claude/skills/implement-engine/SKILL.md",
  "claude/skills/flow-preflight/SKILL.md",
]

[[reuse]]
need = "the rule for when a recorded premise verdict stands"
found = "claude/skills/tomlctl/references/plan-probes.md, When a premise verdict stands"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 28"
result = "pass"
```

## What changed

- `run-milestone.md`: step 3 says when it runs and links the standing rule, with the by-hand rerun for a premise outside the digest; "Build the args" holds for standing verdicts too. To make the pages shorter overall, removed or cut down: the long sentence on which scripts tomlctl executes, the reasons beside the scratch-directory rule, the worker's one-check-call sentence and the no-pool-cap sentence under "Build the args" (the latter is also said under "What comes back"), and the `--milestone` refusal sentence.
- `replan.md`: a relaunch runs the premises that need it.
- `drain.md`: committed drift is answered by the next launch running again a premise whose files changed.
- `SKILL.md` (implement-engine): the Premises row is skipped also when `plan next` names a later step.
- `SKILL.md` (flow-preflight): `plan`, `implement` and `apply` rows require the new features.

`replan.md` and `drain.md` already held uncommitted edits from earlier work of this milestone, which were left as they were.
