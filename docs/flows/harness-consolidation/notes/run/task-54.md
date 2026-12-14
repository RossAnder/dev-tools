Status: done — glimpse no longer reads the execution record, policy, plan_path, checkpoint verdicts and commits, v1 ledger item ids or a --ledger file

```toml run-note
files_touched = ["glimpse/src/model.rs", "glimpse/src/diff.rs", "glimpse/src/app.rs", "glimpse/src/actions.rs", "glimpse/src/flows.rs", "glimpse/src/nav.rs", "glimpse/src/cli.rs", "glimpse/src/main.rs", "glimpse/src/runtime.rs", "glimpse/src/source.rs", "glimpse/src/ledger.rs", "glimpse/src/view/header.rs", "glimpse/src/view/layers.rs", "glimpse/src/view/details.rs", "glimpse/src/view/legend.rs", "glimpse/src/view/items.rs", "glimpse/src/view/mod.rs", "glimpse/src/view/selector.rs", "glimpse/tests/cli.rs", "glimpse/tests/fixtures/review-ledger.toml", "glimpse/tests/fixtures/snapshot.json"]

[[deviations]]
what = "The checkpoint row's pass or fail mark, and the details panel's checkpoint fact, now come from the plan store: a new Index::gate_standing reads the milestone with the checkpoint's id through model::plan::gate_standing over its gate rounds and gate_passed. Before, they came from the snapshot's checkpoint verification. Commits are no longer shown."
why = "The detail says the checkpoint row keeps the gate standing it reads from the plan model, but the code read no plan-model standing there; the closest reading that keeps the row's verdict is to source it from the plan store. In the fixture, checkpoint B now shows a failure mark (its gate round 0 failed), where before it showed none. The other option was to drop the verdict mark entirely."
means = ""

[[deviations]]
what = "Feed::Ledger arms in source.rs and runtime.rs match Feed::Ledger(_) as the backlog, with no inner wildcard on LedgerRef"
why = "These arms have to compile both before and after a later row shrinks LedgerRef to its Backlog variant. A LedgerRef wildcard would be an unreachable-pattern warning afterwards, and an exhaustive Backlog-only arm fails to compile today. Feed::scope now returns WatchScope rather than Option."
means = ""

[[deviations]]
what = "Effort colouring is now only red for a failed task; the Notice enum and its warning level are gone, along with the deferral badge on task rows and the Record section in task details"
why = "Every warning and deferral signal came from execution-record entries"
means = ""

[[deviations]]
what = "The header's third row now shows only a source error or a config warning; header::height and header::render lose their pane_rows parameter"
why = "That row's other content was the latest execution-record flow event"
means = ""

[[deviations]]
what = "Removed the app tests that depended on a second ledger source, a_ledger_from_another_file_starts_its_surface_over and undo_after_the_surface_moved_to_another_ledger_marks_nothing_there, plus the read-only-by-path assertions"
why = "Once LedgerRef is Backlog-only, glimpse has no second source to build those cases from. The source-change plumbing in App::apply_ledger stays for Plan B's review-store variant."
means = ""

[[tangential]]
kind = "debt"
area = "glimpse/src/theme.rs"
summary = "Theme tokens checkpoint (still used), commit, deferral_badge and effort_warning, and the doc on the deferral token that names the execution record, are no longer drawn by any view"
why = "Dead colour tokens and a stale doc comment remain in theme.rs and the README token table; theme.rs is outside this task's files"

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 54"
result = "pass"

[[checks]]
command = "cargo test --manifest-path glimpse/Cargo.toml --bin glimpse -- model:: view::header view::details view::layers view::legend view::items view::mod diff:: ledger:: flows:: cli:: actions:: app:: source::tests runtime:: nav:: view::selector"
result = "pass"

[[checks]]
command = "cargo test --manifest-path glimpse/Cargo.toml --test cli -- once closed_rows"
result = "pass"
```

## What changed

- `model.rs`: removed the `plan_path`, `policy` (`Policy`) and `record` (`RecordEntry`) fields. Removed the checkpoint `commits` and `verification` fields (`Verification`) and `Segment::item_ids`, along with the `Index` record and item-agent lookups (`record_for`, `record_entries`, `agents_for_item`). Added `Index::gate_standing`. Updated the tests to match.
- `diff.rs` and `app.rs`: removed `record_added` from `Changes` and from `change_count`. In `app.rs`, `actions::writable` is replaced by a plain clone of the surface's read source. The test ledger helper `review()` now reads through `LedgerRef::Backlog`.
- `actions.rs`: removed `writable` and its test. `input_target` is now a `matches!` on `LedgerRef::Backlog`.
- `flows.rs`, `nav.rs`, `view/mod.rs`, `view/selector.rs`, `runtime.rs`: removed `plan_path` from `FlowEntry` and its fixtures.
- `cli.rs`, `main.rs`, `runtime.rs`: removed `--ledger`. That covers the `Once::ledger` field, `read_ledger` and the ledger parameter of `render_once`. `--ledger` is now an unknown argument, a usage error with exit code 2.
- `source.rs`: the ledger feed arms no longer name the `File`, `Flow` or `Scope` variants. A fingerprint test now writes `context.toml` where it used to write `execution-record.toml`.
- `ledger.rs`: added a `cfg(test)` `backlog_fixture()`, which copies the backlog fixture into a throwaway root's `.claude/backlog.toml` and reads it through `LedgerRef::Backlog`. The `ledger.rs` and `details.rs` tests use it.
- `view/header.rs`: removed the policy chip and the flow-event row.
- `view/layers.rs`: removed the deferral badge and the checkpoint commits. The verdict mark now comes from the plan store's gate standing.
- `view/details.rs`: removed the Record section, `record_lines` and item-row agents, and dropped item ids from agent segments. The `item_content` signature changed to match.
- `view/items.rs`: removed the item-row agent chip.
- `view/legend.rs`: updated the checkpoint and effort rows.
- `tests/cli.rs`: replaced the `--ledger` cases with `the_ledger_flag_is_refused` and `closed_rows_on_the_tasks_surface_are_a_runtime_error`.
- `tests/fixtures/review-ledger.toml`: deleted.
- `tests/fixtures/snapshot.json`, granted by request Q7, path p1: removed `plan_path`, `policy`, `record` and the checkpoint `commits` and `verification` keys, so `every_fixture_key_survives_a_round_trip` holds.

Request Q7: p1 `glimpse/tests/fixtures/snapshot.json`, granted.

The glimpse README still documents `--ledger` and the execution record. Row 85 holds that file.
