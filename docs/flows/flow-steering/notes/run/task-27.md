Status: done — the engine offers a checkpoint when the facts give a reason, runs an accepted one as a resumable pass, and runs a last cleanup round before the close offer

```toml run-note
files_touched = ["claude/skills/implement-engine/SKILL.md", "claude/skills/implement-engine/references/checkpoint.md", "claude/skills/implement-engine/references/cleanup.md", "claude/skills/implement-engine/references/finish.md", "claude/skills/implement-engine/references/report.md", "claude/skills/implement-engine/references/reentry.md", "claude/skills/implement-engine/references/run-milestone.md"]

[[deviations]]
what = "an ordinary milestone the user names with --milestone while a checkpoint is open lands without a close offer or a cleanup round; the open checkpoint makes both at its end"
why = "the design says such a run ends as --milestone does today, which on the last milestone would offer to close a flow whose checkpoint is unfinished. The pre-flight order in the same design puts an open checkpoint ahead of the close. Offering the close anyway was the alternative"
means = ""

[[deviations]]
what = "an unanswered offer is not asked before the first pick while a milestone is already started, and a resumed pass lets a started milestone that is not its own land first"
why = "the schedule lets no other milestone run beside a started one, so the pass could apply nothing, and its review would read half-finished edits. The started milestone's own finish judges the offer"
means = ""

[[deviations]]
what = "when the user gave --milestone for the flow's last milestone and cleanup is owed, the round is not run and the close is not offered; the debrief names /implement to do both"
why = "with --milestone the engine runs that milestone only, and the round is another milestone"
means = ""

[[deviations]]
what = "in a later session, a pick recorded under an older review run and still open is confirmed with the user before it is applied"
why = "the apply engine reads only the newest run's picks, since a newer triage may have passed the older one over, yet the triage can record one round's picks under several runs. Applying them silently or dropping them silently were the alternatives"
means = ""

[[deviations]]
what = "whether a cleanup round was committed since the newest ordinary milestone is read from commit ancestry, not store order"
why = "a round placed before a deferred milestone can sit earlier in the store than the milestone it followed"
means = ""

[[deviations]]
what = "finish.md step 8 now reads the attempts of every run of the milestone, and the close adds the registry file to the flow commit's path file"
why = "the first is the gap the neighbouring lookup work reported in this file; the second because the flow list never holds the registry, though the text said it did, and the checkpoint's commit relies on the same list"
means = ""

[[tangential]]
kind = "defect"
area = "tomlctl/src/plan/commit_paths.rs"
summary = "plan emit commit-paths --for flow never lists .claude/active-flow.toml, so a close's registry write is left out of the flow-store commit"
why = "plan close rewrites the registry, and the flow list covers only the flow's directories, the backlog, the inputs and linked review stores. The engine text now adds the two paths by hand, which is easy to miss."
proposal = "List the registry and its sidecar in the flow paths when the flow is complete and they changed, then drop the manual step from finish.md."

[[tangential]]
kind = "defect"
area = "claude/skills/implement-engine/references/finish-reentry.md"
summary = "The Sources command in finish-reentry.md reads only the latest run's attempts, so sources recorded before a relaunch are not promoted"
why = "It filters attempts by run_id, while the step that leads to it now reads every run of the milestone."
proposal = "Filter that command by milestone=<id> instead of run_id=<run_id>."

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 27"
result = "pass"
```

## What changed

- `references/checkpoint.md` (new): judging the offer from `plan checkpoint`, asking now or holding it, recording a yes or a no, the five steps of the pass each with its finished test, the checkpoint's own commit, and resuming.
- `references/cleanup.md` (new): whether a round is owed, turning the queue into one milestone, and taking out an item that proves bigger than it looked. The gates, the approval and the placing link to the apply engine's rules.
- `references/finish.md`: the backlog lookup runs at every close. A new part, "What follows the reconciles", fixes the order of the checkpoint offer, the last cleanup round and the close offer, and says how a milestone inside an open checkpoint ends. "Next" is now an ordered list of cases. A dropped milestone counts as finished.
- `references/run-milestone.md`: at stage `done`, an open checkpoint, an unanswered offer and an owed cleanup round come before the close offer. Section 2 resumes or offers a checkpoint before the first pick. `dropped` joins the finished states.
- `references/reentry.md`: the `checkpoint` key, and how an open checkpoint resumes or is left alone under `--milestone`.
- `references/report.md`: an unanswered offer goes in the debrief with its reason, and the report of a pass lands in the checkpoint's commit.
- `SKILL.md`: the step rows, the reference entries, the questions you ask, and the checkpoint commit among rule 8's exceptions.

## What was checked

The read commands the new text names were run against this flow's stores with the installed binary. The write verbs were checked against their help and reference pages only, not run. No checkpoint has been run end to end.
