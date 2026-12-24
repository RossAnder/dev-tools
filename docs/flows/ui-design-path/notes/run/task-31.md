Status: done — the engine sends a milestone with surfaces through the before capture and the finished look, and one with capture states down the old path; no real milestone has been run through it yet

```toml run-note
files_touched = [
  "claude/skills/implement-engine/SKILL.md",
  "claude/skills/implement-engine/references/run-milestone.md",
  "claude/skills/implement-engine/references/gate.md",
  "claude/skills/implement-engine/references/gate-fix.md",
  "claude/skills/implement-engine/references/drain.md",
  "claude/skills/implement-engine/references/finish.md",
  "claude/skills/implement-engine/references/finish-reentry.md",
  "claude/skills/implement-engine/references/reentry.md",
  "claude/skills/implement-engine/references/report.md",
  "claude/skills/implement-engine/references/checkpoint.md",
  "claude/skills/flow-preflight/SKILL.md",
]

[[deviations]]
what = "an uncommitted milestone with surfaces goes to the step `plan next` names at re-entry, and its passed gate is not run again"
why = "the rule for other milestones reruns the gate; after a look the user put off, that would cost a whole gate, and after a landing it would make the landing stale and need it recorded again"

[[deviations]]
what = "the pre-flight and the drain do not count the design document as someone else's edit while it holds only accepted patterns whose commit did not land"
why = "no row owns the document, so a commit refused by a hook would otherwise stop the next invocation on the engine's own edit"

[[deviations]]
what = "the audit of what the run's agents ran allows the capture command of a surface's builder, even where it builds the app first"
why = "the builder's loop has it run that command, and the audit would report each run as a breach"

[[deviations]]
what = "the agent check sits in run-milestone.md at the pick, as a new paragraph"
why = "the spec speaks of the agent check there, but it stood only in check 6 of the pre-flight skill, which leaves the later half to the engine"

[[deviations]]
what = "three report lines were added under the kind `gate`: a surface landed with a blocker, a look still pending, and a look with nothing to show"
why = "the report has a fixed set of kinds, and a kind of its own would need a change in tomlctl"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 31"
result = "pass"
```

## What changed

- `SKILL.md`: the step table has Before capture and Finished look; the Visual pass row says it is for a milestone with
  `ui_states`; the Commit row waits for a landed look. The questions the engine asks gain the finished look and the one
  about an old screen that cannot be captured, and lose none. Both new references are listed.
- `run-milestone.md`: the agents checked for each UI path at the pick, the capture of the old screens ahead of the args,
  and an open `before:<id>` run in the stage check and the stale in-progress rule.
- `gate.md`: "After a passed gate" maps what `plan next` prints to its reference. Rows a look mints are gated with the
  full list and spend no fix round. `gate-fix.md` sends its three ways to a passed gate there.
- `drain.md`: `.implement-runs/` is no drift; a blocker left standing, or a page still called dull, is neither a failed
  row nor a replan input.
- `finish.md`: accepted patterns are written before staging, and the changed paths are added to both path files.
- `finish-reentry.md`: stamping for a milestone with surfaces, and no handover for a look the user has already taken.
- `reentry.md`: the steps `before`, `look` and `change`, and an open `before:<id>` run.
- `report.md`: the critic's word for each surface, and what landed with a blocker. `checkpoint.md`: how to read
  `surface_rounds`.
- `flow-preflight/SKILL.md`: the capability names of both rows, and check 6.

## Not checked

- Nothing was run over a real milestone with surfaces. The step names and their order were compared with the code of
  `plan next`. The new `plan surface list` and `items list` calls were run only on milestones that hold neither surfaces
  nor capture states.
- An open `before:<id>` run of another session is asked about before it is abandoned, like every open run.
