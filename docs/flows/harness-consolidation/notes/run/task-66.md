Status: done — tasks references and the task-store skill now document a canonical, verb-written store with no plan document

```toml run-note
files_touched = [
  "claude/skills/tomlctl/references/tasks.md",
  "claude/skills/tomlctl/references/tasks-write.md",
  "claude/skills/tomlctl/references/tasks-store.md",
  "claude/skills/flow-contract-task-store/SKILL.md",
]

[[deviations]]
what = "tasks-store.md's snapshot section documents the post-cut envelope: three inputs (tasks.toml, agents.toml, plan.toml), no plan_path, flow_status, policy or record keys, checkpoints without commits and verification, and a revision hashed over those three files in that order"
why = "Row 57 cuts the snapshot's execution-record and context reads but does not hold tasks-store.md, so the reference had to state the shape the code will have; D26 puts the reference text first"
means = ""

[[deviations]]
what = "Import-only finding-class rows kept, but their prose was trimmed where it named a cut verb (tasks render in plan/text-unstored and plan/override-held, check --plan in render/drift) and where it explained render or the ref-set gate"
why = "The accept check forbids those strings in all four files, while the constraint and D26 keep every class row and class name for row 57 to remove with the code; Class and Severity cells are unchanged, which is what the finding-class gate compares"
means = ""

[[deviations]]
what = "The [policy] table and [[checkpoints]] stay documented with only checkpoints, max_parallel and commit_granularity; origin, note and the *_note keys, plan_path, last_import_refs, minted_refs, [[import_overrides]] and phase/phase_depth/heading_depth are gone from the schema docs"
why = "Row 57's detail keeps the [policy] and [[checkpoints]] schema until milestone E; the removed keys are written only by the cut import path. policy/origin-value keeps its row as the constraint requires"
means = ""

[[tangential]]
kind = "debt"
area = "tomlctl/src/tasks/snapshot.rs"
summary = "tasks-store.md now states the snapshot's revision hashes tasks.toml, agents.toml and plan.toml in that order, and that checkpoints carry only id, rationale, members, maximal and valid_cut"
why = "Row 57 must make SNAPSHOT_INPUTS and the revision formula match, or the reference drifts from the code; no gate compares them"

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 66"
result = "pass"
```

## What changed

- `claude/skills/flow-contract-task-store/SKILL.md`: rewritten for a store-only plan. The description no longer names the render contract or the renamed-heading trap. The intro says the store is canonical, verb-written and the plan's only copy. §1 drops the import-only fields and the back-compat notes, and folds the v2 side tables (`specs`, `milestones`, `changes`, `audit`, `id_high_water`, `finding_links`) into the main schema. Backlog links now come from the `closes`/`refs` row keys. §2's ref rule is based on titles given to `add`/`add-many`. §5 loses `import-plan`, `--unlock-import-fields`, `batches`, `train` and `render`. The old §6 plan mode, the ensure-artifact note, §8 render contract, §9 auto-import, §10 ref-set gate and the import-only paragraphs under §7 are cut. The writer rule now names the plan worker's one write as part of the rule, not as an exception. Fetch-by-id uses `plan view --for worker`. The halt rule is generic. Recovery restores the store and its sidecar from git, with no `integrity refresh` recipe (R11).
- `claude/skills/tomlctl/references/tasks.md`: removed the `batches`, `train` and `render` sections, `check --plan`, `import_override`, plan mode in the store target, the `flow init` and `render-progress-log` mentions, and the v1 `remove` branch. The snapshot envelope list matches tasks-store.md. The class table keeps every row.
- `claude/skills/tomlctl/references/tasks-write.md`: removed the `import-plan` section, `--unlock-import-fields`/`--relock-import-fields`, the stamp prose, `pruned_override_fields`, the execution-record remarks and the v1/v2 branches in `add`, `update` and `remove`. `--set` now lists `files` and `needs` directly. The `add` `batch` key points at the snapshot's `layers`, not the cut `tasks batches` anchor.
- `claude/skills/tomlctl/references/tasks-store.md`: store shape without the import-only keys or the `items` ledger-verb note. The ref derivation is based on titles, the frozen contracts are rewritten for a store-only plan, and the snapshot read describes the post-cut envelope. Every anchor other docs link to (`store-shape`, `ref-derivation`, `accept-owner`, `accept-expected`, `the-512-node-cap`, `the-snapshot-read`) is kept.

The accept pattern (`tasks (import-plan|render|batches|train)`, `check --plan`, `integrity refresh`, `ensure-artifact`, `flow init`) matches nothing in the four files.
