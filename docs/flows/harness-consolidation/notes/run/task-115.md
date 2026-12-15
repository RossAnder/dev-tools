Status: done — glimpse calls a flow a flow, the unused methods are gone and clippy is clean on every glimpse target

```toml run-note
files_touched = [
    "glimpse/src/plan_state.rs",
    "glimpse/src/view/plan.rs",
    "glimpse/src/model/plan.rs",
    "glimpse/src/surface.rs",
    "glimpse/src/theme.rs",
    "glimpse/src/view/items.rs",
    "glimpse/src/view/plan_details.rs",
    "glimpse/src/view/task_spec.rs",
    "glimpse/tests/cli.rs",
    "glimpse/tests/fixtures/snapshot.json",
    "glimpse/src/form.rs",
    "glimpse/src/view/layers.rs",
    "glimpse/src/model.rs",
    "glimpse/src/rollup.rs",
]

[[deviations]]
what = "The two form tests that called with_other are kept, building the Select through a test helper, and the free-text choice itself stays in form.rs"
why = "They test typing into and requiring the choice, not the deleted builder. Removing the choice too would need glimpse/src/view/form.rs, which the task does not hold, and the detail names only the method."
means = ""

[[deviations]]
what = "The severity_critical, severity_warning and severity_suggestion style fields stay in Theme, though only tests read them"
why = "The constraint keeps the user-settable keys and the detail names only the accessor. Dropping the fields as well would also have cost the light-twin test's assertion on severity_critical."
means = ""

[[tangential]]
kind = "debt"
area = "glimpse/src/form.rs"
summary = "No production form can offer the free-text 'other…' choice: Select's free field is only ever None outside tests"
why = "The field, Field::on_other and its drawing in glimpse/src/view/form.rs are unreachable, and rustc cannot report it"

[[tangential]]
kind = "debt"
area = "glimpse/src/theme.rs"
summary = "The severity_* theme keys style nothing that glimpse draws"
why = "A user can set them with no effect until a findings view reads them"

[[tangential]]
kind = "debt"
area = "glimpse/src/config.rs"
summary = "ItemColumn's doc comments still describe a finding's severity, a finding's file:line and a plan-review section"
why = "Those item surfaces are gone, so the comments describe rows glimpse no longer lists"

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 115"
result = "pass"

[[checks]]
command = "cargo clippy --manifest-path glimpse/Cargo.toml --all-targets"
result = "pass"

[[checks]]
command = "cargo test --manifest-path glimpse/Cargo.toml -- typed_into_other_is_text other_needs_text_when_required item_tokens_default the_area_sits_in_an_aligned task_spec agents_for_orders rollup view::inbox once_selects_the_task"
result = "pass"

[[checks]]
command = "cargo test --manifest-path glimpse/Cargo.toml -- a_task_shows_every"
result = "pass"
```

## What changed

- `plan_state.rs`, `view/plan.rs`: `NOT_V2` is `NO_PLAN`, reading `this flow has no plan store`; the
  tests and module docs follow.
- `model/plan.rs`, `surface.rs`: doc comments drop the qualifier.
- `theme.rs`: `deferral_badge` and `severity` are gone. The token test reads the severity fields
  directly; its assertion on the unknown-severity fallback went with the method. No token changed.
- `form.rs`: `with_other` is gone.
- `view/layers.rs`: `TaskStatus` is imported by the test module only.
- `model.rs`, `rollup.rs`: the struct updates that set nothing are gone.
- `view/items.rs`: the sample row names the `flow-contract-task-store` skill.
- `view/plan_details.rs`, `view/task_spec.rs`, `tests/fixtures/snapshot.json`: the sample actor is
  `orchestrator`, and the fixture's reconcile line says `the task store was reconciled`. No assertion
  quoted the old line.
- `view/task_spec.rs`: the test `a_v2_task_shows_every_spec_section_in_order` is now
  `a_task_shows_every_spec_section_in_order`. The accept pattern does not match `_v2_` inside an
  identifier, so it passed with this name in place; a sweep using the same pattern has the same gap.
- `tests/cli.rs`: the comment, test name and sandbox name drop the qualifier.

The compile check over all targets was run by hand because the task check's lint form does not cover
test targets, where two of the five warnings were. It listed those five before the edit and none after.
After it, the only edit was the `view/task_spec.rs` test rename, which the last test run compiled.
