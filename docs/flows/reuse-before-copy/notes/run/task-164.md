Status: done — the plan dry run is one method that classes a fault by its effect, and the executor holds only the worker view

```toml run-note
files_touched = [
  "claude/agents/plan-executor.md",
  "claude/skills/review-lenses/methods/dry-run.md",
  "claude/skills/review-lenses/lenses/plan-executor.md",
  "claude/skills/review-lenses/checks/two-control-probe.md",
  "claude/skills/review-lenses/checks/falsifiability.md",
  "claude/skills/review-lenses/checks/acceptance-contradiction.md",
  "claude/skills/review-method/references/plan-records.md",
]

[[deviations]]
what = "The cleanup example in plan-records.md now drops a listed file the work never touches, instead of swapping in a needed file"
why = "The old example filed a needed file missing from `files` as cleanup, which the corrected rule calls a defect; executors read these examples"
means = "F158's fix, which names only the method and the agent body"

[[deviations]]
what = "The method's list of what not to read gained `unless the task's detail names it`"
why = "The agent body held that exception and the lens agrees with it; cutting the agent section would have lost it. The alternative, dropping it, would have changed a rule no finding names"
means = "F276's fix, which only cuts the agent section"

[[deviations]]
what = "The look at a milestone's other tasks after the dry run also covers a file two tasks both edit"
why = "The method's own files step asks for that comparison, so step 1 forbade it as well as the lens's probe"
means = "The detail names only the lens's look for a shared capability"

[[deviations]]
what = "The agent body points at step 5 of the method for classing a fault, rather than repeating its cases"
why = "The constraint asks for each rule once, with links from the other pages"
means = "F158's fix, which makes the same change in both places"

[[deviations]]
what = "falsifiability's step 3 now counts predictions as judged statically, where it asked the note to say so for each"
why = "It was a second per-item ask on the page, beside the sentence the finding names"
means = "F163's edit, which names the last sentence only"

[[provides]]
symbol = "Procedure"
path = "claude/skills/review-lenses/methods/dry-run.md"
use = "what a plan dry run may hold, and how it classes a fault"
changed = "A missing needed file or an accept check that cannot run is a defect, not cleanup; other tasks may be compared only after the dry run of a task is written down"

[[provides]]
symbol = "Severity calibration"
path = "claude/skills/review-lenses/lenses/plan-executor.md"
use = "severity of plan task faults"
changed = "An accept check that cannot fail is critical when no other entry on the task discriminates, major otherwise"

[[reuse]]
need = "severity of a vacuous accept check"
found = "claude/skills/review-lenses/checks/falsifiability.md, Vacuous entry"
did = "called"

[[reuse]]
need = "shape of the coverage note, and where a cleared candidate goes"
found = "claude/skills/review-method/SKILL.md, Coverage note"
did = "called"

[[reuse]]
need = "submitting a cell's findings"
found = "claude/skills/review-method/SKILL.md, Store writes"
did = "called"

[[reuse]]
need = "what context a plan dry run may hold"
found = "claude/skills/review-lenses/methods/dry-run.md, step 1"
did = "extended"

[[tangential]]
kind = "defect"
area = "claude/skills/review-method/references"
summary = "The worked examples in plan-records.md and finding-kinds.md give severity major to an accept check that runs a test no task creates, where the plan-executor lens calls a check no correct implementation can pass critical"
why = "An executor copying the example rates below its own calibration"
proposal = "Set both examples to critical"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 164"
result = "pass"
```

## What changed

- `plan-executor.md` (agent): the context section maps refs to ids and points at step 1 of the method. The brief and design are gone from the description, the opening line and the invented-decisions bullet. Classing points at step 5, submitting at `review-method`'s Store writes with `--dry-run` first, and the note's shape at its Coverage note.
- `dry-run.md`: step 1 says when other tasks may be looked at, step 5 classes by effect, and Coverage keeps counts.
- `plan-executor.md` (lens): the severity of a check that cannot fail is split, and the shared-capability probe points at step 1 of the method.
- `two-control-probe.md`: `vacuous` takes its severity from falsifiability; `guard-alone` stays critical.
- `falsifiability.md`, `acceptance-contradiction.md`, `two-control-probe.md`: the coverage note counts, and cleared candidates go in the rule-out file.
- `plan-records.md`: a `plan-executor` cell is excepted from reading the brief, the design files and the human view; the cleanup example matches the new rule.

The sites F163 and F280 name in other files were left to the task that holds them.
