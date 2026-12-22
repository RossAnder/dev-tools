Status: done — duplication and intent-fidelity are owed through `flow_at`, and the duplication lens counts the flow's own copies and reads the owner record

```toml run-note
files_touched = [
  "claude/skills/review-lenses/lenses/duplication.md",
  "claude/skills/review-lenses/lenses/intent-fidelity.md",
  "claude/skills/review-engine/references/compose.md",
]

[[deviations]]
what = "the owner-record probe also runs `tomlctl owners list` once without `--touching`, beside the per-path read the detail names"
why = "`--touching` keeps only entries whose owner or `paths` meet the given path, so a new copy in a file no entry names would match nothing and the outcome asks for any new copy of an owned concern"

[[deviations]]
what = "the lens's `duplicated-logic` definition and its 'Does not flag' line on the rule of three were amended too"
why = "both stated the rule of three without exception and would have contradicted the new probes"

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 16"
result = "pass"
```

## What changed

- `duplication.md`: `apply_when = { flow_at = "standard" }`, activation unchanged. Two new probes: copies made since the assignment's `flow_base` count together wherever they sit, so the flow's second copy is a finding, anchored inside the slice with the others in `instances`; and a new copy of a concern in the owner record is reported at once. A third new bullet says when to set `owner` and `owner_concern`, and to repeat a recorded concern's wording so entries merge. The `Owns` definition and two 'Does not flag' lines were brought into line.
- `intent-fidelity.md`: `apply_when = { flow_at = "quick" }`, activation still `opt-in`.
- `compose.md`: the bullet adding intent-fidelity by hand is replaced by one saying the catalogue owes both lenses through `flow_at`, that `--lens -<id>` still removes one, and that the run then needs a waiver. The admission order now names the forced and `flow_at` tiers between the floor and signal tiers, matching the `Tier` order in `tomlctl/src/review/cells/mod.rs`.

The root `CLAUDE.md` still says `references/compose.md` adds `intent-fidelity` on flow-bound runs. That file belongs to another task of this milestone, whose edit should drop or correct the sentence.
