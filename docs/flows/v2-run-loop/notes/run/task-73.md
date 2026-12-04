Status: done — gate-list now emits every declared lock of a gate as a `locks` array, carried into the narrow list and the engine's lock lines

```toml run-note
files_touched = [
  "tomlctl/src/plan/gate/list.rs",
  "tomlctl/tests/plan_emit.rs",
  "claude/skills/implement-v2-engine/references/gate.md",
  "claude/skills/implement-v2-engine/references/gate-fix.md",
  "claude/skills/tomlctl/references/plan.md",
  "claude/skills/tomlctl/references/plan-engine.md",
]

[[checks]]
command = "rustfmt --edition 2024 --check tomlctl/src/plan/gate/list.rs tomlctl/tests/plan_emit.rs"
result = "pass"

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^plan_emit::gate_meta/) | test(/^plan_run_records::/) & test(/narrow/)'"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"

[[checks]]
command = "tomlctl review reproduce-status --flow v2-run-loop --milestone apply-1 --slug v2-run-loop --expect gone"
result = "not-run"
```

## What changed

Took the finding's primary fix (copy every lock), not the alternative (refuse a second lock per gate).

- `tomlctl/src/plan/gate/list.rs`: `gate_sets` filters `gate_locks` for every entry naming the command and sets `locks` to the array of paths, in stored order, when any; `narrow_list` copies `locks` in place of `lock`.
- `tomlctl/tests/plan_emit.rs`: `gate_meta_rerun_and_lock_are_copied_onto_the_entry_they_name` now gives the suite gate two locks and asserts both appear in `locks`, and the held gate's single lock as a one-item `locks`.
- `gate.md`: the gate-list description names `locks`; step 7 writes one `lock:` line per path; the stopped-agent reap passes one `--lock` per path.
- `gate-fix.md`: the base rerun gives one `lock:` line per path (prefixed with the base tree); the narrow list carries `locks` with one `lock:` line per path.
- `plan.md`: `--gate-lock` row says a gate may take several locks, all printed as its `locks`.
- `plan-engine.md` (granted by request Q5, item p1 `granted`): the gate-list key table and the narrow-list line name `locks`. The file already held another task's uncommitted edits; only those two lines were changed.

The narrow test run also covered the `plan_run_records` narrow-list tests, all passing. The reproduce-status accept check is the gate's and was not run.
