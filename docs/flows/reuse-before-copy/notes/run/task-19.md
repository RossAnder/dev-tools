Status: done — both worker bodies look for existing code before writing, may ask for a file for the sake of reuse, and record what they built and looked for

```toml run-note
files_touched = ["claude/agents/plan-worker-lite.md", "claude/agents/plan-worker-deep.md"]

[[deviations]]
what = "the look before the first edit is a short section of its own, Looking first, which step 7 opens by naming"
why = "step 7 is already the longest step, and the look, the precedent words and the reuse request belong together; writing it all inline in step 7 was the alternative"
means = ""

[[deviations]]
what = "a path asked for only for reuse has a name, reuse item, and each passage on failing excepts it by that name"
why = "the exception has to stand in several places, and a name keeps each to a few words; spelling it out each time was the alternative"
means = ""

[[deviations]]
what = "the exception was also added to the plan-worker-forbidden-ops block, in its rule on edits outside the task's files"
why = "that rule also said a task whose file request was denied is failed, which the detail's list of four passages leaves out"
means = ""

[[deviations]]
what = "an old copy left in a file the task does not hold is recorded as a tangential entry of kind debt"
why = "the rules say to name it in the note but not where; the block's entries are what later steps read, and prose alone was the alternative"
means = ""

[[deviations]]
what = "a need found after the one request was posted is treated as denied"
why = "a request for reuse is now posted early, so a later need has no request left; the text did not say what happens then"
means = ""

[[provides]]
symbol = "Looking first"
path = "claude/agents/plan-worker-deep.md"
use = "what a worker looks for before it writes, and what a reuse item of its request is"
changed = "a worker looks before it writes, and a denied reuse item no longer fails its task"

[[reuse]]
need = "the rules on which copy is kept and what may change"
found = "claude/skills/implement-engine/references/shared-code.md"
did = "called"

[[reuse]]
need = "how a body tells a worker where an engine reference is"
found = "the surface section of the same block"
did = "followed"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 19"
result = "pass"
```

## What changed

The same edits went into the shared blocks of `claude/agents/plan-worker-lite.md` and `claude/agents/plan-worker-deep.md`:

- Step 2 names the `What you can use` section and the `Owners` line together, in place of the sentence on `Owners` alone.
- Step 7 opens with the look. The new section, Looking first, says where to look, points to `shared-code.md` for the rules, and gives the meaning of `call`, `extend` and `follow`.
- Under Asking the orchestrator, wanting to improve an existing helper and call it is reason enough to ask for its file, and the same request asks for the files of other old copies. Such a request is posted before the work that depends on it.
- Step 7, the `failed` definition, the `denied` ruling and the rule on edits outside the task's files each except a reuse item.
- The note's sample and list gain `[[provides]]` and `[[reuse]]`. The paragraph on tangential discoveries is folded into its list entry, and the line on where a failure's reason lives into step 10.

Outside the shared blocks, the deep body's bullet on the task's files and the lite body's on a file outside the task carry the same exception. The lite body also says that improving what nearly fits is not a gap to fail on.

Each body is 17 lines longer than it was. The check on the command names in the agent bodies was listed for the gate.
