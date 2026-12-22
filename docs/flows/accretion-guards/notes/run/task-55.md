Status: done — a thrown agent leaves a named error, labels carry summaries and slices, and the test cleanups are in

```toml run-note
files_touched = [
  "claude/workflows/review-pipeline.js",
  "claude/workflows/plan-review.js",
  "claude/workflows/tests/harness.test.mjs",
  "scripts/shared-blocks.toml",
  "tomlctl/src/review/add.rs",
  "tomlctl/src/review/schema_out.rs",
  "tomlctl/src/review/cells/append.rs",
  "tomlctl/tests/common/mod.rs",
  "tomlctl/tests/review_runs.rs",
  "tomlctl/tests/plan_drift.rs",
  "tomlctl/tests/tasks_write.rs",
  "tomlctl/tests/review_reconcile.rs",
  "tomlctl/tests/owners.rs",
  "tomlctl/tests/flow_tracking.rs",
  "claude/skills/tomlctl/references/review.md",
  "claude/skills/review-method/SKILL.md",
  "claude/skills/review-engine/SKILL.md",
  "claude/agents/plan-review-lead.md",
]

[[deviations]]
what = "The review-pipeline index carries `summaries` only when launched with `with_summaries: true`, which plan-review.js passes"
why = "The conversation reads at most 8,000 characters of a direct launch's result, and up to 160 characters per finding would push out escalations; leaving `reverify` with a bare id was the alternative"
means = "reuse the map from the waves' cell returns when review-pipeline's index can carry it"

[[deviations]]
what = "`review plan` prints the common folder alone, or the first entry with `+N`; it uses the second form when a different multi-entry slice of the wave has the same folder"
why = "Two slices of one folder would otherwise get the same text, the fault being fixed; always printing the first entry was simpler but says less about a whole-folder slice"
means = "the slice's common folder or first entry, and `+N` for the rest"

[[tangential]]
kind = "debt"
area = "claude/skills/review-engine/references/agent-waves.md"
summary = "The Returns paragraph spells out the cell-return's finding fields and now lacks the optional `summary`, as it already lacked `same_as`; docs/design/review-system.md does the same"
why = "A hand-kept copy of a shape `tomlctl review schema cell-return` prints goes stale with each new field"
proposal = "Name the schema command there instead of listing the fields"

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 55"
result = "pass"

[[checks]]
command = "node --test claude/workflows/tests/*.mjs pi/tests/workflow-host.test.mjs"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast, filtered to the owners, review_reconcile, flow_tracking, review_add and review_cells modules, the owner and signature_text tests, and the unit tests of the three edited source modules"
result = "pass"
```

## What changed

- `review-pipeline.js`: joins the `workflow-caught` shared block, and every cell, verifier, panel seat, batch and checker dispatch of a wave runs through `caught`. `record` reports a throw with the ids left unverified, and a thrown cell reports its cause and gets status `error`. An id-to-summary map feeds the verifier and panel labels. A cell's label leads with its slice, then its lenses.
- `plan-review.js`: `CELL_LIST` takes an optional `slice`, and `reverify` labels carry the summary gathered from the waves.
- `scripts/shared-blocks.toml`: `review-pipeline.js` is listed under `workflow-caught`.
- `add.rs`, `schema_out.rs`: `review add` prints each finding's `summary`, on a sealed cell too, and the `cell-return` schema allows it as an optional string.
- `cells/append.rs`: `review plan --ndjson` prints a short `slice` text per written cell. Unit tests cover its forms.
- `harness.test.mjs`: new tests for a thrown checker, a thrown verifier, and the verifier, reverify and slice labels. The label cut test uses a two-unit character, the `lenses` schema is compared whole, the conflicts test puts the unrelated task first, and the duplicate reproduce test is gone with its log assertion moved to the test above it.
- `tests/common/mod.rs`: `sign_commits`, `OWNERS_STORE` and `owner_rows` replace the copies in the six test files.
- `review.md`, `review-method`, `review-engine` and `plan-review-lead.md` state the new fields.

The 133 selected Rust tests and 78 Node tests passed. The whole suite was not run here. The unit tests in `append.rs` were appended through a shell heredoc rather than the Edit tool; the task check's format check passes on that file.

The labels need the rebuilt `tomlctl` installed: an older binary prints neither `summary` nor `slice`, and the labels then keep their earlier form.
