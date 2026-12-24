Status: done — the reference for the old screens before the launch and the one look before the commit is written; it has not been run on a real milestone

```toml run-note
files_touched = ["claude/skills/implement-engine/references/finished-look.md"]

[[deviations]]
what = "the look is one picker question for the whole milestone: land, keep the old screen, or not now, with a change typed under Other"
why = "the dialogue skill allows no option that needs typing to be usable; one question per surface was the alternative, and costs a click for each surface"

[[deviations]]
what = "a surface the user does not mention in a typed answer lands, and the question says so beforehand"
why = "the look record refuses a surface left unanswered, and asking after it would be a second question"

[[deviations]]
what = "when a gate runs again after a landing and every state is unchanged, the landing is recorded again without asking"
why = "`plan next` wants a landing newer than the last gate, and the user has already answered for the same screens; asking again was the alternative"

[[deviations]]
what = "an old screen that cannot be captured, twice over, is asked about before the launch: stop, or go on without the comparison"
why = "the spec does not say; once a worker has edited the tree the old screen is lost, so the choice cannot wait for the look"

[[deviations]]
what = "a surface with no capture at all after the gate stops the milestone uncommitted and is reported, with no question"
why = "the spec says a capture fault mints no row, and the page cannot be written without a picture"

[[deviations]]
what = "accepted patterns are written into the design document at the commit step, not at once after the look"
why = "a surface can land beside one that is still to change, and a document edited in between would be a stray change in the next launch's tree"

[[tangential]]
kind = "defect"
area = "tomlctl/src/plan/critique.rs"
summary = "the round after the gate, read for changed states only, drops what the earlier round said of the parts"
why = "`read_build` carries blockers and state verdicts over but not `parts`, and the finished page shows the newest critique alone, so a part called forced can be missing from the page. The reference has the orchestrator read the earlier critique for its chat text"
proposal = "carry the earlier round's parts over as its blockers are, or have the page read both rounds"

[[tangential]]
kind = "defect"
area = "claude/agents/plan-worker-deep.md"
summary = "no worker may put a binary file back as HEAD has it"
why = "the row that keeps the old screen restores files by hand from `git show`, since restore, checkout and redirection are all forbidden, and that cannot be done for an image or a font"
proposal = "allow the row that takes a surface out `git apply -R` on that surface's own saved patch"

[[tangential]]
kind = "question"
area = "claude/skills/ui-capture/SKILL.md"
summary = "the capture contract does not say whether a second run into the same --out keeps the first run's entries in geometry.json and capture.json"
why = "a further theme takes a run of its own into the same folder; a command that rewrites both files would leave the first theme's states reported as missing"
proposal = "say in the contract that a run adds to the two files in its --out"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 30"
result = "pass"
```

## What changed

- `claude/skills/implement-engine/references/finished-look.md` (new): where each step `plan next` prints starts, the
  capture of the old screens before the launch, the six steps from the passed gate to the question, how the answer is
  recorded, the row each answer mints, how accepted patterns reach the design document, and what is committed.

## For the task that routes the engine here

- The steps `before`, `look` and `change` each have a row in the file's first table.
- The paths the design-language skill returns are added to both path files of the work commit, since
  `plan emit commit-paths` lists only files a row owns. `finish.md` should say the same.

## Not checked

- No milestone has been run through it, so neither the dispatches nor the wording of the question has met a user.
- The flags and record keys were compared with the `tomlctl` references and with the code of `plan critique`,
  `plan page`, `plan run look` and `plan next`, not by running them over a real surface.
