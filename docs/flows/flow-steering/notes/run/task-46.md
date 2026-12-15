Status: done — a dropped apply task settles its findings, a checkpoint can be ended early, and a milestone run ahead of or named beside a pass goes to the right place

```toml run-note
files_touched = [
  "claude/skills/apply-engine/SKILL.md",
  "claude/skills/implement-engine/references/apply-rows.md",
  "claude/skills/implement-engine/references/checkpoint.md",
  "claude/skills/implement-engine/references/finish.md",
  "claude/skills/implement-engine/references/finish-reentry.md",
  "claude/skills/implement-engine/references/reentry.md",
]

[[deviations]]
what = "The drop procedure is written once, as `Dropping an apply row` in apply-rows.md, and finish-reentry.md states its order and points there"
why = "The finding asked for it in both places; two copies of four steps would drift"
means = "F143's fix text"

[[deviations]]
what = "Ending a checkpoint early goes on by the whole list of step 5 (close, report, commit, Next), not only the commit and Next"
why = "finish.md's Next assumes the close offer already ran, so going straight there would end a finished flow with no close offered"
means = "F144's fix text"

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 46"
result = "pass"
```

## What changed

- `apply-rows.md`: new subsection `Dropping an apply row`: read the links, remove the row, reconcile each store, then dismiss or defer the reopened findings. It also says how a store outside the flow's directory reaches a commit, since the removal deletes the link that would have listed it.
- `finish-reentry.md`: the drop option of the parked re-ask follows that subsection, and its description tells the user the finding is dismissed with the task.
- `checkpoint.md`: a pick neither `open` nor `scheduled` counts as settled; a late yes while a milestone is `started` goes by section 5, which is no longer limited to a later session; `Ending it early` is new in section 5, and is offered wherever the pass stops on something left open; step 5 ends a `--milestone` invocation only once the named milestone has run.
- `finish.md`: with a checkpoint open, an ordinary milestone that section 5 settled or ran first returns to the pass, and any other named by the user ends the invocation. Items 1 and 4 of `Next` match.
- `reentry.md`: `An open checkpoint` points at `Ending it early` and gives the same return rule.
- `apply-engine/SKILL.md`: `--before` from a checkpoint names the next unfinished milestone that is neither `started` nor `unstamped`.

Choices the spec left open: milestones of the pass not yet started when it is ended early stay in the flow as ordinary work, unless the user wants them dropped.

The command names and outcomes used were checked against the `tomlctl` references and `answered` in `tomlctl/src/plan/checkpoint.rs`, where a run finished with any outcome reads `finished`. The first task check failed on a `<store-flag>` placeholder the command lint reads as a positional, so the commands use `--slug <s>` with the `--scope` form named in prose. The accept check on reproductions is the gate's.
