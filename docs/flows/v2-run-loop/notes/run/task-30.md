Status: done — Design now proposes uncovered CI steps as gates, sets gate rerun/lock/base metadata, asks Directions and the read-back by v2-dialogue, links Self-edits to the implement engine's rule, and reads cold-read verdicts and counts first.

```toml run-note
files_touched = ["claude/skills/plan-v2-engine/references/write-and-prove.md"]

[[deviations]]
what = "The CI-parity answers are recorded as one decision of class cost, surfaced = true, with the steps left to CI in rejected."
why = "The spec says propose each step for the user to confirm but not how the answer is kept; one decision mirrors how Directions records its pick and keeps the store showing that parity ran. Easy to unwind, nothing a user sees changes."
means = ""

[[deviations]]
what = "The Self-edits link targets the implement engine SKILL.md's #rules heading, since the rule is numbered item 9 there with no heading of its own."
why = "No finer anchor exists in claude/skills/implement-v2-engine/SKILL.md."
means = ""

[[checks]]
command = "grep -q -- '--gate-rerun' claude/skills/plan-v2-engine/references/write-and-prove.md && grep -q '.github/workflows' claude/skills/plan-v2-engine/references/write-and-prove.md"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"
```

## What changed

`claude/skills/plan-v2-engine/references/write-and-prove.md` (503 to 507 lines, no split):

- Directions: the choice is asked by the `v2-dialogue` question rule. There is one option per direction, the recommended one first, each option's `preview` holds its trade-offs, and steering goes through Other.
- Read-back: the match question follows `v2-dialogue`. The changed points go in the matching option's `preview`, and corrections go through Other.
- Self-edits: the snapshot and fresh-session sentences are replaced by a link to the implement engine's Rules, Self-edits. The paragraph keeps the plan-side rule that self-edit rows wait for the milestone that installs the binary.
- New **CI parity** paragraph, placed after the project-limit paragraph. It reads the CI definitions (`.github/workflows/*.yml` and similar), lists the uncovered steps that touch the plan's paths, proposes each as a gate with a preview and a leave-to-CI option, adds the confirmed ones, and records one decision.
- New **Gate metadata** paragraph covering `--gate-rerun`, `--gate-lock`, `--base-link` and `--base-copy`, linked to the `plan milestone add` flag table.
- Cold read, Apply the results: read the `Verdict:` line and the index's `unactionable` and `false_premises` counts first. A clean verdict with both counts at zero needs no more reading.

The elaboration half of D16 belongs to `elaborate.md`, which is a sibling's file and was not touched.
