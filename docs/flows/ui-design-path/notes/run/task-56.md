Status: done — a build that is given up leaves the tree, and its patch is removed once the version that stands is proved to be back

```toml run-note
files_touched = ["claude/skills/implement-engine/references/surface-loop.md", "claude/agents/plan-worker-deep.md", "claude/agents/plan-worker-lite.md"]

[[deviations]]
what = "the shared block now lets a builder use git apply on the changes.patch of its surface's rounds, where it said its own rounds"
why = "a change-<n> builder puts back a version that an earlier task's round saved, which the old words could be read to forbid"
means = "the shared block changes only by the one removal"

[[deviations]]
what = "a builder that gives a round up first compares the two patches, and leaves out of the swap each file another row changed since the version was saved"
why = "a version judged as after-<n> may carry a later fix that its saved patch does not hold, and the plain swap would lose it"
means = "the four commands of step 7 as they stand"

[[provides]]
symbol = "A round you give up"
path = "claude/skills/implement-engine/references/surface-loop.md"
use = "how a builder puts back the version whose critique stands and removes the patch of the build it gave up"
changed = "a builder whose open printed no readings no longer leaves its build in the tree or its patch in the round's folder"

[[provides]]
symbol = "When you are a restart"
path = "claude/skills/implement-engine/references/surface-loop.md"
use = "how a restarted builder sees that it had given a round up, or was in the middle of it"
changed = "captures without a patch no longer always mean step 3"

[[reuse]]
need = "swap two versions of a surface by their patches"
found = "claude/skills/implement-engine/references/surface-loop.md step 7"
did = "called"

[[reuse]]
need = "leave another row's work out of a swap"
found = "claude/skills/implement-engine/references/finished-look.md, Putting a version in or out by its patch"
did = "followed"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 56"
result = "pass"
```

## What changed

- `surface-loop.md`: step 5 sends a builder with no readings to a new part of step 7, "A round you give up". It finds the version (following `previous` back from an `after-<n>`), looks for another row's work, swaps with the four commands already there, and then runs `rm <round-dir>/changes.patch`. When the version cannot be put back, or has no patch, the patch stays and the note says so. The task check and what follows it now stand under "Before you finish", for whichever round landed.
- The restart table has a line for a round already given up, and the text below it covers a builder stopped partway: patch still there with the version back in place, or neither version in the tree.
- Both worker files: the shared block allows `rm` on the `changes.patch` of a round of the task's own surface that its loop gave up, and nothing else.

## What was tried

In a throwaway repository in the scratchpad I ran the round 2 case: the swap, the removal, and the comparison a restart makes. The added file was gone, and the patch saved again was identical to round 1's. The `change-<n>` case, the `--exclude` path and the stopped-partway cases were reasoned from `critique.rs` and not run.
