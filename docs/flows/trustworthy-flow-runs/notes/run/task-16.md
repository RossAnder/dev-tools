Status: done — milestones carry a ui_describe map, written by --ui-describe, emitted as visual.describe and checked by plan check

```toml run-note
files_touched = [
  "tomlctl/src/tasks/schema.rs",
  "tomlctl/src/cli/types/plan.rs",
  "tomlctl/src/plan/milestone.rs",
  "tomlctl/src/plan/emit.rs",
  "tomlctl/src/plan/check.rs",
  "claude/skills/tomlctl/references/plan-milestone.md",
  "claude/skills/tomlctl/references/plan-engine.md",
  "claude/skills/tomlctl/references/plan.md",
  "claude/skills/tomlctl/references/tasks-store.md",
]

[[deviations]]
what = "The two accept tests are unit tests in src/plan/emit.rs (calling the --ui-describe parser then the visual object builder) and src/plan/check.rs (calling the new check on an in-memory store), not CLI integration tests in tomlctl/tests/"
why = "tests/plan_emit.rs and tests/plan_check.rs are outside the task's files; the unit tests exercise the same parse and emit path. The alternative was a request for both test files, costing a wait for an equivalent test"
means = "none stated; the accept checks name only the test functions"

[[deviations]]
what = "visual.describe is printed only when some state or control has a description, and only for names in ui_states or ui_controls"
why = "Keeps the existing exact-match test gate_list_visual_holds_states_controls_and_looks (tests/plan_emit.rs, not held) passing and matches the 'present only when not empty' idiom of held/proofs; a name in neither list is plan check's warning, not the inspector's input"
means = "detail: describe, a map over the milestone's states and controls that have one"

[[deviations]]
what = "On update, --ui-describe upserts by name (other names keep their text); --clear-ui is refused alongside --ui-describe, as it is with --ui-state and --ui-control"
why = "The detail says a later --ui-describe for the same name replaces it, and does not say update replaces the whole map; refusing --clear-ui with it follows the existing 'set two different ways' rule"
means = ""

[[deviations]]
what = "ui_describe is stored as a BTreeMap (a [milestones.ui_describe] sub-table, keys sorted)"
why = "Deterministic bytes on every write; the TOML table has no meaningful order. A Vec of pairs was the alternative, keeping insertion order at the cost of a second representation"
means = ""

[[checks]]
command = "tomlctl plan task-check --slug trustworthy-flow-runs --task 16"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/a_ui_description_update_replaces_only_its_name_and_clear_ui_empties_them$/) | test(/a_milestone_ui_description_round_trips_and_is_skipped_when_empty$/)'"
result = "pass"
```

## What changed

- `tomlctl/src/tasks/schema.rs`: `MilestoneSpec.ui_describe: BTreeMap<String, String>`, read strictly
  from a `ui_describe` table (a non-table or non-string value errors, so it is never erased at the
  next write), written only when not empty, so stored milestones read and write unchanged.
  Round-trip test added.
- `tomlctl/src/cli/types/plan.rs`: repeatable `--ui-describe 'NAME :: TEXT'` on `plan milestone add`
  and `update`; `--clear-ui` help now says it empties descriptions too.
- `tomlctl/src/plan/milestone.rs`: `parse_ui_describe` splits on the first ` :: ` through the
  existing `parse_gate_pairs`, checks the name with the ui-name rule (split out as
  `ui_name_well_formed`), and lets a later value for a name replace an earlier one. `add` stores
  it; `update` upserts by name, `--clear-ui` empties the map, and the audit row's field is
  `ui_describe`. Unit test added.
- `tomlctl/src/plan/emit.rs`: the visual object is built by `visual_object`, which adds `describe`
  for described states and controls. Accept test `a_described_state_is_emitted_for_the_visual_pass`.
- `tomlctl/src/plan/check.rs`: `plan/ui-describe-unknown` (warning) per non-dropped milestone naming
  each described name in neither list. Accept test `a_description_of_an_unknown_state_is_reported`.
- References: the flag rows in `plan-milestone.md`, the check class row in `plan.md`, the stored key
  in `tasks-store.md`, and `describe` in `plan-engine.md`'s `visual` row, edited in place so the
  file stays at 598 lines.

The task check passed (rustfmt reformatted schema.rs, as expected). Review edits
(`milestone_edit`) do not take `ui_describe` as a field; nothing asked for that.
