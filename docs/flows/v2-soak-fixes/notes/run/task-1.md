Status: done — gate::run_dir now owns list.toml, the outcome vocabulary, result.json and the id files; runner, list writer and record go through it

```toml run-note
files_touched = ["tomlctl/src/gate/run_dir.rs", "tomlctl/src/gate/mod.rs", "tomlctl/src/gate/run_list.rs", "tomlctl/src/plan/gate/run_dir.rs", "tomlctl/src/plan/gate/record.rs"]

[[deviations]]
what = "plan run gate's RunDir now reads list.toml with the runner's strict reader (gate::run_dir::read_list) instead of its own lenient parse, which skipped rows with no id or command and accepted keys of the wrong type"
why = "one codec was the outcome; a list the runner would refuse never produces a .log.passed file, and RunDir::load already returns None without one, so only a list.toml edited by hand after its run reads differently (now as a run with no list)"
means = "behaviour stays identical"

[[deviations]]
what = "ListEntry keeps tier as Option<String> with a tier() accessor defaulting to suite, and the writer always writes keep_going = true without the struct modelling it"
why = "the plan writer omits tier when unset and always writes keep_going; modelling both this way keeps list.toml byte-identical while the runner and record read the defaulted tier"
means = ""

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 1"
result = "pass"
```

## What changed

- `tomlctl/src/gate/run_dir.rs` (new): `Outcome` and `NotRunReason` with `as_str` and `parse`; `ListEntry`, `Report` and `List` with `read_list` (the runner's validating reader, moved unchanged) and `write_list` (the plan writer's key order, moved unchanged); `CommandResult`, `RerunResult` and `RunListResult` with `not_run`, the compact and full JSON forms, `RunListResult::write` for `result.json` and `RunListResult::parse` to read it back; `log_path`, `IdFile`, `id_path`, `write_ids` and `parse_ids` for `<id>.log.ids` and `<id>.log.passed`. It reads no flow store. Unit tests round-trip a list, a result and the id files, and check the outcome vocabulary and two list refusals.
- `tomlctl/src/gate/mod.rs`: declares `pub(crate) mod run_dir`; `CommandResult` is re-exported from it, so `plan/task_check.rs` compiles unchanged.
- `tomlctl/src/gate/run_list.rs`: the outcome and result types, the `Entry`/`List` loader, its TOML helpers and `write_ids` are gone; the runner reads `read_list`, compiles the transient patterns via `List::transient_regexes`, and writes `result.json` through `RunListResult::write`. `blocks.txt` stays here, since only the runner writes it.
- `tomlctl/src/plan/gate/run_dir.rs`: `write` builds a typed `List` and calls `write_list`; `TIER_CLEANUP` and `DEFAULT_TIMEOUT_S` are re-exports of the shared constants, so `emit.rs`, `list.rs` and `task_check.rs` compile unchanged. The script's report format is now a `ReportFormat`, not a string.
- `tomlctl/src/plan/gate/record.rs`: `RunDir` holds `gate::run_dir::ListEntry` rows, reads id files through `id_path` and `parse_ids`, and reads `result.json` through `RunListResult::parse`, comparing with `Outcome::NotRun` and `NotRunReason::Tier` instead of string literals. Every read still goes through `read_gate_log`, so the record still reads only files under the temp directory or `.implement-v2-runs/`.

The task check passed: its formatter rewrote the four edited Rust files, and clippy, the dispatch tests, the three grep accept checks and `gate::run_dir::` tests all passed. Byte identity of `list.toml` rests on the unchanged insertion order (toml is built with `preserve_order`) and on the round-trip test, which writes a list twice and compares the bytes. The gate's integration suite (`gate_replay`, `plan_emit`, `plan_task_check`) is the wider proof.
