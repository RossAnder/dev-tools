Status: done — the implement engine offers plan close after the flow's last milestone and at a stage-done re-entry, and marks its commits

```toml run-note
files_touched = [
  "claude/skills/implement-v2-engine/SKILL.md",
  "claude/skills/implement-v2-engine/references/finish.md",
  "claude/skills/implement-v2-engine/references/report.md",
  "claude/skills/implement-v2-engine/references/run-milestone.md",
]

[[deviations]]
what = "The close question's 'recommended when warnings exist' is decided from a read-only preview before asking: plan emit schedule, review list --count-by status and backlog reconcile --select counts, since plan close has no dry run"
why = "The warnings plan close prints are only known after it writes; the preview reads the same sources it reads (the flow review store's unverified/open/scheduled findings and the backlog reconcile buckets unlinked/stalled/in-progress, per tomlctl/src/plan/close.rs)"
means = ""

[[deviations]]
what = "finish.md's Next rule now ends the invocation after the flow's last milestone instead of going back to run-milestone step 2 for an empty pick"
why = "Without it the report of the last milestone was recorded after the flow-store commit and stayed uncommitted, so the close result would not land in the flow-store commit (notes/flow-closer.md, third finding)"
means = ""

[[deviations]]
what = "Added a 'Close offer' row to SKILL.md's step table, and reworded the Out of scope bullet to 'Closing the flow unasked' rather than deleting it"
why = "The step table lists every step with its skip rule; the out-of-scope list still states what the engine never does on its own, which is closing without the user's pick"
means = ""

[[deviations]]
what = "The close results and warnings are printed in the report's Next only, never staged as report entries"
why = "Report entry kinds are fixed by tomlctl plan run report and glimpse; the same printed-only pattern the report already uses for the local-mode line"
means = ""

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 30"
result = "pass"
```

## What changed

- `references/finish.md`, step 10: the commit-conventions invocation now states `ENGINE-AUTOCOMMIT: implement` in the context handed to the skill, never the message, for the milestone commit and every other engine commit, and the flow-store commit repeats it. A new "Offer to close the flow" paragraph sits after the stamp, `backlog reconcile --apply` and the apply reconcile, before the flow-store commit: gated by the schedule reporting every milestone `done` or `empty` (the base-tree test), it previews the warnings, asks "Close the flow" or "Leave it open" by the v2-dialogue rule (leave-it first and recommended when a warning exists), runs `tomlctl plan close --slug <slug>` only on that pick, and notes that `context.toml`, `.claude/active-flow.toml` and their sidecars are in the `--for flow` list (FlowPaths includes the registry). A refusal closes nothing and is quoted. The Next rule ends the invocation after the last milestone so the report and close land in the flow-store commit.
- `references/run-milestone.md`, pre-flight stage `done`: after settling handovers, unless `context.toml` already reads `complete`, the same offer runs; a close is committed on its own, staged and committed by the four paths only, with the marker in the skill's context; no commit in local mode.
- `references/report.md`: Next's "status still to be moved" line became the close result (closed, left open, or the refusal) with each warning and its ids.
- `SKILL.md`: rule 8 states the marker and allows the re-entry close commit beside the handover commit; the step table gains the close offer; the "Closing the flow" out-of-scope bullet became "Closing the flow unasked"; the `/implement`/v1 line is deleted.
