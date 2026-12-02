Status: done — orphan outcome lines and incomplete normal gate rounds are refused

```toml run-note
files_touched = ["tomlctl/src/plan/gate_blocks.rs", "tomlctl/src/plan/run_gate.rs", "tomlctl/src/plan/emit.rs", "tomlctl/tests/plan_run_records.rs", "claude/skills/tomlctl/references/plan-run.md"]

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml"
result = "pass"

[[checks]]
command = "cargo nextest run (plan_run_records, plan::gate_blocks, plan::run_gate)"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"
```

## What changed

- gate_blocks.rs: an `outcome: ` line that is neither a pass line nor directly after a `command: ` line is refused naming its line; four `orphan_outcome_` tests.
- emit.rs: gate-list's command computation extracted into `gate_sets`; `owed_commands` (pub(super)) returns the round's owed commands less those carried from the previous round's whitespace-only carry. gate-list output unchanged.
- run_gate.rs: a record without `--rerun` is refused when rows omit an owed command (`--base` returns earlier); three `incomplete_round_` tests.
- plan_run_records.rs: five tests recording partial normal rounds gained the missing rows.
- plan-run.md: documents both refusals.

Carry semantics: a round N is held to the commands left after round N-1's whitespace carry. This is my reading of "less the commands it carries or holds"; held commands are excluded.

One test, `plan_emit::lane_flow_doc_edit_is_elaborating_while_a_plan_session_overlaps`, failed in a broader run; it is outside this task's files (sibling in-flight work). The test-file edit was made with a byte-preserving script rather than the Edit tool.
