Status: done — gate verdict rules moved into tomlctl/src/plan/gate/verdict.rs, no behaviour change

```toml run-note
files_touched = [
  "tomlctl/src/plan/gate/verdict.rs",
  "tomlctl/src/plan/gate/list.rs",
  "tomlctl/src/plan/gate/record.rs",
  "tomlctl/src/plan/gate/mod.rs",
  "tomlctl/src/plan/mod.rs",
  "tomlctl/src/plan/next.rs",
]

[[deviations]]
what = "verdict.rs keeps its own private TIER_TASK and TIER_CHEAP constants (moved with pre_gate from record.rs) rather than importing list.rs's copies"
why = "a pure move; record.rs already held its own copy, and raising list.rs's constants' visibility would be an edit outside the move. Easy to unify later"
means = ""

[[deviations]]
what = "record.rs's base-recording tests (base_no_ids_*) stay in record.rs and call verdict::is_base_failure; only the_round_outcome_follows_its_commands moved, with a local copy of the command() fixture helper"
why = "those tests exercise apply_base, which stays in record.rs; is_base_failure is only an assertion inside them"
means = ""

[[tangential]]
kind = "debt"
area = "tomlctl/src/plan/schema.rs"
summary = "The doc comment at schema.rs:222 names `plan::gate::list::closing_run` as plain code text; it now lives in plan::gate::verdict"
why = "stale pointer for a reader; not a rustdoc link, so no build breaks"
proposal = "change the text to `plan::gate::verdict::closing_run` when a task holding schema.rs next touches it"

[[checks]]
command = "tomlctl plan task-check --slug trustworthy-flow-runs --task 1"
result = "pass"
```

## What changed

- `tomlctl/src/plan/gate/verdict.rs` (new): holds `owed_commands`, `round_outcome`, `pre_gate`, `gate_passed`, `Closing` and `closing_run`, `held_passed`, `rows_since`, `only_routed_base`, `none_unrun` and `is_base_failure`, each moved verbatim. `is_base_failure` is list.rs's version (it requires `outcome == Fail`); record.rs's copy is gone, and its one caller in `record_base` passes only Fail rows, so nothing changes. The `closing_run_tests` module moved whole from list.rs, and `the_round_outcome_follows_its_commands` moved from record.rs.
- `list.rs`: the moved functions and their test module removed; `fix_rows` and `instant` raised to `pub(in crate::plan)` for `rows_since`; unused `GateAcceptKind` and `GateOutcome` imports dropped.
- `record.rs`: calls `verdict::` for `owed_commands`, `round_outcome`, `pre_gate`, `gate_passed`, `closing_run` and `is_base_failure`; its copies of `round_outcome`, `pre_gate`, `is_base_failure` and the now-unused `TIER_TASK` and `TIER_CHEAP` consts removed. The module-doc link now points at `verdict::Closing::closes`.
- `gate/mod.rs`: declares `pub(super) mod verdict`.
- `plan/mod.rs`: re-exports `gate::verdict::gate_passed`, so `tasks/snapshot.rs` compiles unchanged.
- `next.rs`: the import is split. `gate_sets` and `stands_for` still come from list, and `gate_passed` and `only_routed_base` now come from verdict.

The task check passed: format (it applied one rustfmt fix to list.rs's import line), workspace clippy, the dispatch tests, both grep accept checks and `plan::gate::` nextest.
