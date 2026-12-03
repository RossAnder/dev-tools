Status: done — `plan emit commit-notes` prints each milestone row's newest attempt summary and not-run check commands

```toml run-note
files_touched = ["tomlctl/src/plan/emit.rs", "tomlctl/src/cli/types/plan.rs", "tomlctl/tests/plan_emit.rs", "tomlctl/tests/output_options.rs", "claude/skills/tomlctl/references/plan-engine.md"]

[[deviations]]
what = "Added a fourth test, commit_notes_without_a_plan_store_list_every_row_empty, beyond the three the detail names"
why = "The leaf reads plan.toml through optional_plan, so a flow with no plan store is a distinct path worth pinning; it is easy to drop"
means = ""

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml --all-targets"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check (plan_emit.rs, output_options.rs; stdin for emit.rs and cli/types/plan.rs)"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-tests=fail -E 'test(/^plan_emit::commit_notes_/)'"
result = "not-run"
```

## What changed

- `tomlctl/src/cli/types/plan.rs`: new `PlanEmitOp::CommitNotes` leaf and `PlanEmitCommitNotesArgs` (`--slug`, `--milestone`, the read integrity flags).
- `tomlctl/src/plan/emit.rs`: `commit_notes` loads the milestone's task store (refusing an undeclared milestone, as every emit leaf does) and the optional plan store, and for each row whose `checkpoint` is the milestone, in store order, takes the last `[[attempt]]` for that task in store order as the newest (`plan run notes` upserts on `(task, run_id)` and appends a new run's attempt, so the last entry is the newest run). It prints `{"tasks": [{id, title, summary, not_run}]}`, `not_run` holding the `command` of each `not-run` check. Read-only; writes nothing.
- `tomlctl/tests/plan_emit.rs`: four `commit_notes_` tests: newest attempt's summary and not-run checks win over an older attempt and rows of another milestone are left out; a row whose checks all ran has an empty `not_run`; a row with no attempt has empty `summary` and `not_run`; no `plan.toml` lists every row empty.
- `tomlctl/tests/output_options.rs`: the leaf's `read` case, keyed on `tasks`.
- `claude/skills/tomlctl/references/plan-engine.md`: contents entry, synopsis line and a `plan emit commit-notes` section with its flag and key tables.

The accept check is the gate's (`Run by: gate`) and was not run here. The capability name is not registered, since the milestone's last task registers them.
