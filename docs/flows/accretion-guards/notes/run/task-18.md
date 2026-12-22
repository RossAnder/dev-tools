Status: done — the implement engine runs one duplicate check per multi-task milestone, between the settle drain and the gate

```toml run-note
files_touched = [
  "claude/skills/implement-engine/SKILL.md",
  "claude/skills/implement-engine/references/duplicate-check.md",
  "claude/skills/implement-engine/references/drain.md",
  "claude/skills/implement-engine/references/report.md",
  "claude/skills/implement-engine/references/reentry.md",
]

[[deviations]]
what = "The duplicates:<id> run is closed ok after every duplicate the note names is minted, dropped or settled by the user, not as soon as the note is on disk"
why = "plan next treats a finished run as the check done for good, so a session ending between the close and the minting would lose what the note named; left open, re-entry abandons the run and checks again. Closing at once is simpler and never repeats the agent, but loses the findings"
means = ""

[[deviations]]
what = "The fix row's accept also greps the home file for a copy's own definition when a copy sits in the home itself"
why = "the question asks for logic written more than once, which one file can hold; a grep over files other than the home would pass with that copy still there"
means = ""

[[tangential]]
kind = "debt"
area = "claude/skills/implement-engine/references/run-milestone.md"
summary = "The pre-flight's lists of open runs /implement settles name implement:, reproduce: and visual: but not duplicates:"
why = "With a duplicates:<id> run open, its done-stage and open-run paragraphs do not cover it; reentry.md's open-run rule now does"
proposal = "Add duplicates:<id> to each of those lists"

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 18"
result = "pass"
```

## What changed

- `SKILL.md`: a Duplicate check row in the step table, the check's fix rows in the loop sentence, its reference in the list, and the vetting line now names two checks before the gate.
- `references/duplicate-check.md` (new): the dispatch, judging and settling each duplicate, the fix row with its owner note and grep accept check, and closing the run.
- `references/drain.md`: step 6 goes by way of the check when `plan next` names `duplicates`.
- `references/report.md`: the two `gate` lines, both `needs_person = false`. The debrief always mentions a check that errored.
- `references/reentry.md`: the step index row, the open-run rule for a `duplicates:<id>` run, and the unstamped-milestone path.

The dispatch itself has not been exercised; the first multi-task milestone run with this text is its first live use.
