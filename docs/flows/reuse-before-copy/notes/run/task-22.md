Status: done — the duplicate check settles each copy by its class, records every outcome, and runs beside the reproduce check on review fixes

```toml run-note
files_touched = [
  "claude/skills/implement-engine/references/duplicate-check.md",
  "claude/skills/implement-engine/references/drain.md",
  "claude/skills/implement-engine/references/apply-rows.md",
  "claude/skills/implement-engine/references/reentry.md",
  "claude/skills/implement-engine/references/finish-reentry.md",
  "claude/skills/implement-engine/SKILL.md",
  "claude/skills/backlog-capture/references/in-a-flow.md",
]

[[deviations]]
what = "on a review-fix milestone with no round due, a home the user picked waits as a backlog item holding the pick, rather than being minted at once"
why = "one constraint settles such a copy as on any milestone, another allows an added round only for a differs copy the fixes wrote; asking at once and letting the picked fix wait meets both"
means = ""

[[deviations]]
what = "a waiting copy that fails one of the cleanup tag's four tests still becomes a backlog item, but untagged and raised with the user"
why = "the detail says a waiting copy becomes a cleanup item whatever its class; tagging one that is not small or clear would break the tag's own rule, and dropping it would lose a copy that can cause trouble"
means = ""

[[deviations]]
what = "an open duplicates run with a whole note is settled before any row of the milestone is launched, and the rows an earlier session minted are counted rather than minted again"
why = "the detail says only that it is settled from the note; the minted rows are pending at that point, so waiting for every row to be done would launch them before the check is recorded"
means = ""

[[deviations]]
what = "finish-reentry.md tells the engine to skip a worker-reported copy that the duplicate check already settled"
why = "the detail does not say what to change in that file; without it the same copy would be sorted into the backlog a second time"
means = ""

[[provides]]
symbol = "Duplicate check"
path = "claude/skills/implement-engine/references/duplicate-check.md"
use = "the procedure of the check: dispatch, settling by class, review-fix milestones, recording, and a note an earlier session left"
changed = "older code is compared as an equal, and an `other` copy goes to the backlog or is dropped instead of to a fix"

[[reuse]]
need = "the rules on which copies matter, which version is kept and where the home is"
found = "claude/skills/implement-engine/references/shared-code.md"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 22"
result = "pass"
```

## What changed

- `duplicate-check.md`: rewritten. The dispatch reads the copies workers reported and adds them to the question as places to look, and asks for the `toml duplicates` block. Settling goes by class: the three classes that cause trouble get a fix row, one row for all that share files; `other` goes to the backlog or is dropped. A home is checked against the unfinished rows of other milestones. New sections cover a milestone of review fixes, recording the outcomes before the run is closed, and a note an earlier session left. `area-cleanup.md` is named in backticks and not linked, since it does not exist yet.
- `drain.md`, "When every row is done": the three checks are a numbered list in order, with the `beside` key and the shared launch.
- `apply-rows.md`, "Reproduce check": the first pass may have the duplicate check beside it, and the launch of fix rows waits for both.
- `reentry.md`: the `beside` key, the `reproduce` row of the step index, and the exception to the open-run rule.
- `finish-reentry.md`: stamping on re-entry points to the drain's order instead of repeating it, and the sorting of discoveries skips a copy the check settled.
- `SKILL.md`: the step row, the reference list, with `shared-code.md` added, and the sentence on what vets the work.
- `in-a-flow.md`: the cleanup tag's third test also passes a fix that folds copies into the better one and leaves no user worse off.

The listing commands on the page (attempts, holders of a home, earlier fix rows) were run against this flow's own store and print what the page says. The recording command writes the store, so it was not run. The test that lints every command in the pages is owned by the gate; the task check ran its declared subset.
