Status: done — the visual Workflow takes an optional all-or-nothing describe map into each inspector's state lines, and visual.md passes it and audits the inspectors' reads

```toml run-note
files_touched = [
  "claude/workflows/implement-visual.js",
  "claude/workflows/tests/visual.test.mjs",
  "claude/skills/implement-engine/references/visual.md",
]

[[deviations]]
what = "Each transcript agent is tied to its inspector group by a fifth --read-path over the capture directory: the group is the one whose <state>.png or .txt it read. An agent that read no capture, or captures of more than one group, cannot be tied, so its barred read voids every control of the launch."
why = "agents audit rows name the transcript file (agent-<id>), never the group or its note path, and the engine never reads a transcript itself. Without a tie it could neither void one inspector's controls nor apply the own-note exception. The alternatives were voiding every control on any barred read, which is stricter than the spec and would relaunch whenever one inspector strays, or trusting the inspector's self-reported coverage line, which is no audit at all."
means = "detail: void every control verdict of an inspector that read one"

[[deviations]]
what = "The Workflow prints a description as '; shows: <text>' after the looks on a state's line. The engine keeps the visual launch's Transcript dir: path in <runs>/transcripts-<runId>.txt, as the worker launch does. Before the audit relaunch, it deletes exactly the note paths the index names, not a glob."
why = "The detail left the separator, the transcript file's place and the deletion form open. A glob over visual-<id>-<r>-*.md would also match another milestone whose id has a hyphen (B-1 round 2 against B round 1)."
means = ""

[[deviations]]
what = "A round with some void controls is judged on its other controls. The ok outcome reads 'every control not void sound'. The all-void relaunch applies only when the round has at least one control."
why = "The detail says a void control 'counts as not judged' and relaunches only when every control is void, so a partly void round has to go on. Without the guard, a round with no controls would count as all-void."
means = ""

[[checks]]
command = "tomlctl plan task-check --slug trustworthy-flow-runs --task 23"
result = "pass"
```

## What changed

- `claude/workflows/implement-visual.js`: `describeProblems` validates an optional `describe` arg. It must be an object with exactly one own entry for every asked state and control, no other keys, and each value matching `ONE_LINE`. Anything else refuses the launch. With `describe`, every state line of the prompt ends `; shows: <text>`, a control's line the same as a clean state's. Without it, the prompt is byte-identical to before. `meta.whenToUse` mentions the new arg. The return shape and `SCRIPT_VERSION` are unchanged.
- `claude/workflows/tests/visual.test.mjs`: `statesOf` now accepts the optional tail, and a `stateLines` helper is added. Three tests are new: a described control's line is shaped like a clean state's (and no prompt says `control`), a launch without describe prints no description, and a partial or malformed describe is refused with no agent started. The existing test that no prompt says which states are controls is kept.
- `claude/skills/implement-engine/references/visual.md`:
  - §1 names `visual.describe`.
  - §5 copies it into the args only when complete, leaves the key out otherwise, names a partial one in the report, and keeps the launch's `Transcript dir:` path in `<runs>`.
  - §7 opens with **The inspectors' reads**, which runs `tomlctl agents audit --transcripts <transcripts> --read-path ...` over the capture declaration, the capture command's source, `.claude/flows/` and `docs/flows/<slug>/notes/run/visual-`. A barred read voids the control verdicts of the inspector that made it, unless the read is of that inspector's own note. When every control is void, the round is relaunched once at the same round, after its notes are deleted, under a new run start. A second all-void round finishes failed, mints nothing and goes to `needs_human`.
  - The finishing criteria now skip void controls.
