Status: done — both worker bodies use what neighbours are building, take a last look at their own change, correct a wrong check by position and command, and record the concern a function answers

```toml run-note
files_touched = [
  "claude/agents/plan-worker-deep.md",
  "claude/agents/plan-worker-lite.md",
]

[[deviations]]
what = "a granted write no longer tells the worker to run any accept check that reads the target, beside the same words removed for a granted change"
why = "the Checks section forbids running an accept check by hand, and the task check runs them all after the last edit; leaving the line was the alternative, and kept a contradiction"
means = ""

[[provides]]
symbol = "Looking first, the last look"
path = "claude/agents/plan-worker-deep.md"
use = "the one reading of a finished change for repeats in the files a worker holds; the lite body carries the same text"
changed = "a worker reads its own diff once more before the task check"

[[provides]]
symbol = "Asking the orchestrator"
path = "claude/agents/plan-worker-deep.md"
use = "how a worker names the accept entry it corrects and the corrected command; the lite body carries the same text"
changed = "a change to `accept` carries `accept` and `check`, and a granted one is run by the task check, not by hand"

[[reuse]]
need = "the rules on which version of a copy is kept"
found = "claude/skills/implement-engine/references/shared-code.md"
did = "called"

[[reuse]]
need = "how a change item names an accept entry"
found = "claude/skills/tomlctl/references/plan-request.md, Naming an accept entry"
did = "followed"

[[reuse]]
need = "the worker procedure both bodies share"
found = "claude/agents/plan-worker-deep.md, the plan-worker-procedure block"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 11"
result = "pass"
```

## What changed

Both bodies took the same edits, all inside the shared block:

- Step 2 says what to do when an unfinished neighbour is to build what the task needs. The view prints a
  neighbour's title and outcome but not its files, so the step names the read command that lists them.
- Step 8 and **Looking first** add the last look.
- **Asking the orchestrator** shows `accept` and `check` in the payload, says only a change to `accept`
  carries them, since the verb refuses them on any other field, and says what a grant does.
- The note's example and its `[[provides]]` line take `owns`.

To pay for these, three repeats went: what to do about a reuse item that was not granted is said once, in
**Looking first**; the list of checks never run by hand no longer explains the narrow check a second time;
and step 7 leaves the form of `needs_files` to the **Return** section.

Each body grew by 1019 bytes, against a limit of 1024, so a later addition to the shared block before this
milestone's commit has to take something out.
