Status: done — narrow gate lists and narrow runs added; only a full run can pass the milestone's gate

```toml run-note
files_touched = [
  "tomlctl/src/plan/gate/list.rs",
  "tomlctl/src/plan/gate/record.rs",
  "tomlctl/src/plan/schema.rs",
  "tomlctl/src/plan/emit.rs",
  "tomlctl/src/cli/types/plan.rs",
  "tomlctl/tests/plan_emit.rs",
  "tomlctl/tests/plan_run_records.rs",
  "claude/skills/tomlctl/references/plan-engine.md",
  "claude/skills/tomlctl/references/plan-run.md",
  "claude/skills/tomlctl/references/plan-store.md",
]

[[deviations]]
what = "plan run gate now prints `scope` and `gate_passed` on every record, not only on narrow ones"
why = "no tomlctl reader outside the gate module decides whether a milestone's gate passed, so the rule 'only a full run passes the gate' had no visible output; `gate_passed` (the latest run by round then seq is full and passed) gives it one and is what the narrow_ test asserts. The one exact-shape test of that output was updated"
means = "detail: make every reader that decides whether the gate passed read only full-scope runs"

[[deviations]]
what = "the narrow list maps a narrow run's failed command back to its full command by recomputing the narrow list of the round before (its `narrows`), recursively"
why = "a recorded narrow run stores the filled rerun string, not the full command, and the spec adds no stored key for it; the earlier rounds' runs and fix rows do not change once the next round starts, so the recomputation is stable. Alternative weighed: store `narrows` on GateCommand, a further schema key for one reader"
means = "design/gate.md#narrow-rounds (no mapping rule stated)"

[[deviations]]
what = "--narrow on plan run gate excludes --base and --accept and may be combined with --rerun only when the round's latest run is narrow (a full --rerun into a narrow latest run is refused likewise); --narrow with --round 0 is refused"
why = "the spec names neither combination; refusing a scope mix keeps a merged run's scope truthful"
means = ""

[[deviations]]
what = "a narrow entry also carries the full command's `rerun` and `lock`; a fix-row check already listed as a command or as a `narrows` is not listed again; a command the full list no longer names gets source `round:<n>`; a narrow run writes no `tree`"
why = "small choices the spec leaves open, all easy to unwind: rerun lets the verification agent flake-check a narrow entry, lock lets reap find it, and the carry only ever reads full runs"
means = ""

[[tangential]]
kind = "debt"
area = "tomlctl/src/plan/gate/record.rs"
summary = "record_base still maps base rows onto the round's latest run whatever its scope, so a base rerun recorded against a narrow run writes base_* keys onto the narrowed command strings"
why = "the design leaves base acceptances unchanged; whether a base rerun should target the latest full run instead is a later call"

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml --all-targets"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check (list.rs, record.rs, emit.rs, schema.rs, cli/types/plan.rs, tests/plan_emit.rs, tests/plan_run_records.rs)"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- plan::gate:: plan::schema::tests::a_narrow"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-tests=fail -E 'test(/^plan_emit::narrow_/)'"
result = "not-run"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-tests=fail -E 'test(/^plan_run_records::narrow_/)'"
result = "not-run"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-tests=fail -E 'test(/^plan_emit::gate_list_after_a_whitespace_only_round_runs_only_what_failed$/)'"
result = "not-run"
```

## What changed

- `tomlctl/src/plan/schema.rs`: `GateScope` vocabulary (`full`, `narrow`) and `GateRound.scope`; read as `Full` when absent, written only as `narrow`. `NARROW_SCHEMA_VERSION = 8` (now `SCHEMA_VERSION`), stamped by `write_version` through `holds_narrow_shapes()` only when a narrow run is held. Unit test `a_narrow_gate_run_round_trips_and_stamps_its_tier`.
- `tomlctl/src/plan/gate/list.rs`: `narrow_list` (built once, used by the emitter and the recorder's completeness check), `fix_rows` (task-store `[[changes]]` add entries reasoned `gate <m> round <n+1>: `, plus `base <m>: ` added after round n's latest run), `fill_rerun` for `{ids}`, `{ids_regex}`, `{ids_each:<flag>}` (whole command when there is no template or ids, or an id holds `'`), `latest_run`, `gate_passed`. `whitespace_round` reads only full runs; `owed_commands` reads the carry for round 1 from round 0 (`round > 0`).
- `tomlctl/src/plan/gate/record.rs`: `--narrow` records `scope = narrow`, checked by `check_exact` against exactly `narrow_list(round - 1)` (missing and extra both refused); round 0 refused; `--rerun` refuses a scope mix; a narrow run stores no tree; `--accept` of kind `accept` refused while the round's latest run is narrow, naming `--after-round`. Output gains `scope` and `gate_passed`.
- `tomlctl/src/plan/emit.rs`, `tomlctl/src/cli/types/plan.rs`: `plan emit gate-list --narrow <n>` (clap-conflicts with `--after-round`) prints `{commands, scope: "narrow"}`; output without `--narrow` is unchanged. `plan run gate --narrow` flag.
- Tests: `tests/plan_emit.rs` `narrow_*` (placeholders, whole-command cases, fix-row selection incl. `--narrow 0` taking `round 1:` rows and not `round 0:`/`round 2:`, mapping a narrowed command back, flag conflict, no run). `tests/plan_run_records.rs` `narrow_*` (exact record accepted, missing/extra refused, passing narrow run leaves `gate_passed` false and blocks `accept`, round 1 carry from round 0, stamp 8); the one exact-output test gained `scope` and `gate_passed`.
- Docs: plan-engine.md (`--narrow`, Narrow lists), plan-run.md (`--narrow`, Narrow runs, output keys, accept refusal), plan-store.md (`scope` key, stamp 8).

## Readers that decide whether a milestone's gate passed

Searched `GateOutcome`, `latest_run` and `gate_round` across `tomlctl/src` (glimpse excluded). Outside the gate module none reads a gate run's outcome (`run_notes.rs` and `run_report.rs` `latest_run*` read `[[run]]` records, `view.rs` a run outcome). Inside it: `whitespace_round` (now full runs only), `check_accept` (refuses `accept` on a narrow latest run), and the new `gate_passed`. `record_base` is left scope-blind (see tangential).

## Checks

The three accept checks are `Run by: gate` and were not run. Clippy (`--all-targets`, so the new tests compile) and the cheap lib-test subsets pass. A first clippy attempt failed only on `tomlctl/src/gate/mod.rs` naming missing `os_windows.rs` and `reap` modules, a sibling's in-flight edit; it compiled clean once that settled. The dispatch tests first caught a `[a | b]` alternation in a fenced command in plan-engine.md, which is now split into two lines.
