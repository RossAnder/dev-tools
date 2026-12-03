Status: done — finish.md drafts the commit body from commit-notes; report.md prints the close in the v2-dialogue shape

```toml run-note
files_touched = ["claude/skills/implement-v2-engine/references/finish.md", "claude/skills/implement-v2-engine/references/report.md"]

[[deviations]]
what = "report.md keeps the stored text formats as a per-kind table (kind, stored text, the part it prints under) and adds a separate printed-shape section, rather than rewording the stored lines"
why = "the constraint keeps the stored report shape unchanged and glimpse reads the stored text; only the printed order and wording change"
means = ""

[[deviations]]
what = "Decided for you is filled from the deviations the run's attempts record (an added items-list read per run_id); requests stay under For the record"
why = "the v2-dialogue mapping names 'decisions recorded agent-assumed during the run', but no verb lists decisions per run, while attempts already store each worker's choices made without asking; requests carry needs_person = false, and the skill puts those under For the record"
means = ""

[[deviations]]
what = "finish.md's parked re-ask question was brought under v2-dialogue: the 'unblock it another way' option was dropped for 'or pick Other and tell me', and the picked label (or its description) is the answer unless a note overrides it"
why = "milestone B applies the dialogue rule at each question site in a task's files; that option needed typing to be usable"
means = ""

[[deviations]]
what = "The visual cap is stated as 'its last round, round 2' at each finish.md site; the stored gate text 'visual failed after round <n>' is left as it is"
why = "one wording for the cap, matching visual.md's 'two rounds at most'; the stored text is part of the stored report shape the constraint keeps"
means = ""

[[checks]]
command = "grep -q 'commit-notes' claude/skills/implement-v2-engine/references/finish.md"
result = "pass"

[[checks]]
command = "grep -q 'v2-dialogue' claude/skills/implement-v2-engine/references/report.md"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"
```

## What changed

- `claude/skills/implement-v2-engine/references/finish.md`: step 10's message paragraph now reads `tomlctl plan emit commit-notes --slug <slug> --milestone <id>` and drafts the body from the attempts' summaries. It never claims a `not_run` check as run or proven, and it leaves a required not-run check to the drain to turn into a fix task. Both ignored-path sentences add "unless `tomlctl.flowStoresTracked` is true". The visual cap lines now say "its last round, round 2". The accepted visual round is described as a `gate` entry printed under For the record. The parked re-ask follows the v2-dialogue question rule.
- `claude/skills/implement-v2-engine/references/report.md`: the old section-by-section printout is replaced by "The printed shape": an opener (what happened, then "Nothing." or a numbered action list), then Built, Needs you (with a per-kind what-it-says and what-to-do table), Decided for you (the attempts' deviations), Next, and For the record (the `needs_person = false` entries). The stored kinds and texts are unchanged and now sit in one kind / stored text / prints-under table, with the gate text lines listed under it. Record the report states that `ignored` builds nothing when `tomlctl.flowStoresTracked` is true, and that the close asks no tracking question and writes no key. A stale cross-reference that pointed step 11 at drain.md now points at finish.md.

The finish.md sentence sending required not-run checks to the drain depends on task 25 adding that rule to drain.md. It links the file, not a step number.
