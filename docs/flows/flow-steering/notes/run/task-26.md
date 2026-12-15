Status: done — every milestone close now looks up the ground it touched, and sorts what the run raised by the shared procedure

```toml run-note
files_touched = ["claude/skills/implement-engine/references/finish-reentry.md", "claude/skills/implement-engine/references/gate.md", "claude/skills/implement-engine/references/gate-fix.md", "claude/skills/implement-engine/references/visual.md", "claude/skills/implement-engine/references/drain.md"]

[[deviations]]
what = "a base failure the user backlogs or waives is found again by the tag base-<slug>-<id>, not by a fixed opening of its summary"
why = "when the failure is an item the store already holds, the new wording is only recorded on it as a repeat, and backlog list --grep does not search recorded wordings, so a later round would ask about it again. Keeping the summary prefix was the alternative; it works only for newly minted items"
means = ""

[[deviations]]
what = "an accepted gate failure and an accepted visual defect are minted as kind defect, not debt"
why = "the capture skill keeps a known fault a defect even when someone must decide what to do about it"
means = ""

[[deviations]]
what = "work the user picks to address now goes into a milestone of its own, placed before the next unfinished one, never into the closing milestone"
why = "the shared procedure leaves this to the calling engine, and the closing milestone's gate has already run. Adding rows to it would reopen that gate and hold up its commit"
means = ""

[[deviations]]
what = "the lookup waits when the milestone ends without going on to its commit, such as after a pause or a parked row"
why = "nothing is settled by work that is neither gated nor committed, and the milestone comes back through the step later. Sorting what the run raised is not held back"
means = ""

[[deviations]]
what = "the side findings are read for every run of the milestone, not only the latest"
why = "a relaunch after a replan never passes through step 8, so the entries of the run before it were left unsorted"
means = ""

[[tangential]]
kind = "defect"
area = "claude/skills/implement-engine/references/finish.md"
summary = "The step 8 trigger in finish.md reads only the latest run's attempts, so a relaunched milestone can skip what its earlier runs raised"
why = "Its command filters attempts by run_id, and a relaunch after a replan does not pass through step 8. When the last run raised nothing, the trigger does not fire and the earlier runs' side findings and sources are never sorted or promoted."
proposal = "Filter that command, and the sources command in finish-reentry.md, by milestone=<id> instead of run_id=<run_id>."

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 26"
result = "pass"
```

## What changed

- `finish-reentry.md`: the opening paragraph says the lookup runs at every close. Section 8 keeps its heading, which finish.md names, and now has three parts: "Look up the ground the milestone touched", "Sort what the run raised" and "Sources". The first two link to the shared procedure and give only what it needs from this engine: the paths, the proof to cite before the commit exists, where the candidates come from, how an entry's fields fill a row, and where picked work goes. The sources text is unchanged.
- `gate.md`: a flaky command is sent on as a `defect` tagged `flaky-test`.
- `gate-fix.md`: the base-failure and accepted-gate captures use the new kind, fields and `backlog seen`, and are not raised again, since the user has just ruled on them. The milestone added for a moved gate command takes the `serves` or `support` of the one it came from.
- `visual.md`: the accepted-look capture uses the new kind and fields.
- `drain.md`: the pointer to steps 8 to 11 names the lookup, and side findings wait for step 8 unless an answer changes what the milestone runs next.

Until the trigger in finish.md is changed, the lookup is written as unconditional but is still reached only through that trigger. The step to point there is "Look up the ground the milestone touched" in section 8.

The `seen`, `check`, `add-many` and tag-filter behaviour the text relies on was tried with the installed binary in a throwaway repository: a probe line refuses any key beyond the five named, and `--grep` does not match a wording recorded by `seen`.
