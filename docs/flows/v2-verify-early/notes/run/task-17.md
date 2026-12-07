Status: done — the gate list opens with a task tier of unpassed or stale task checks, and attempts take their checks from result.json

```toml run-note
files_touched = ["tomlctl/src/plan/gate/list.rs", "tomlctl/src/plan/run_notes.rs", "tomlctl/tests/plan_emit.rs", "tomlctl/tests/plan_run_records.rs", "claude/skills/tomlctl/references/plan-engine.md", "claude/skills/tomlctl/references/plan-run.md", "tomlctl/src/plan/task_check.rs", "tomlctl/src/plan/emit.rs", "tomlctl/src/plan/gate/run_dir.rs"]

[[deviations]]
what = "A recorded check counts as passed when its outcome is pass, fixed or flaky, not only pass"
why = "fixed and flaky both end in a passing run over the files the digest was taken after, and the constraint says a check that passed against the row's current files is not run again; the attempt mapping reads the same three as pass"
means = "design/verify.md#gate-list: each check that is missing, not pass, or stale"

[[deviations]]
what = "The pending tier is added by a new list::add_pending, called from plan emit gate-list's full path, rather than inside gate_sets_with"
why = "gate_sets_with takes no slug, so it cannot find .implement-v2-runs/<slug>/checks/; it also feeds plan approve's counts, plan run gate's owed commands, the narrow and base lists and plan task-check itself, none of which should carry the tier. Alternatives weighed: a slug parameter on gate_sets_with (touches six callers and makes task-check recompute every row's list) or deriving the slug from the store (it holds none)"
means = "detail: make plan emit gate-list put, in tier task, each pending check"

[[deviations]]
what = "A pending check whose command the list already names is not added a second time"
why = "plan run gate keys a round's commands by text, so a duplicate would collapse; a gate-owned check kept as a command is also a task-check test entry and already runs in its own tier"
means = "design/verify.md#gate-list tier task entries"

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml --all-targets"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check (each edited .rs file)"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-tests=fail -E 'test(/^plan_emit::pending_/) | test(/^plan_run_records::attempt_checks_/)'"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"

[[checks]]
command = "grep -q 'result.json' over task_check.rs, gate/list.rs and run_notes.rs (contract C4)"
result = "pass"
```

## What changed

- `tomlctl/src/plan/gate/list.rs`: new `add_pending` builds each milestone row's task-check list with `task_check::build`, reads `.implement-v2-runs/<slug>/checks/task-<id>/result.json`, and treats a check as passed only when the file's digest equals `files_digest` over the row's files now and a check of the same kind and command there is pass, fixed or flaky. Every other check goes first in the list as tier `task`, with `source = "task:<id>:c<n>"`, `kind`, and the entry's rerun, locks, timeout_s, build_lock and fix. A missing or unparseable result.json leaves all of the row's checks pending.
- `tomlctl/src/plan/run_notes.rs`: an attempt's `checks` come from the task's result.json when it exists, resolves inside `.implement-v2-runs/` and holds a `checks` array. pass, fixed and flaky map to pass; fail and timeout to fail; anything else to not-run. Every other field still comes from the note.
- Granted by request Q7 (all three paths granted): `task_check.rs` makes `build`, `Check` and its `kind` and `entry` fields `pub(in crate::plan)`. `emit.rs` calls `add_pending` with the slug on the full gate-list path. `run_dir.rs` has `RunEntry::from_list` read `fix`, so a pending entry's fix is written as `<id>.fix.sh`.
- Tests: `plan_emit::pending_*` (missing, failed, noise, stale, passed-and-fresh left out, files form with fix plus the no-duplicate rule) and `plan_run_records::attempt_checks_*` (outcome mapping, note fallback, missing note). Two existing gate-list tests were updated for the new tier: `gate_list_orders_gates_then_gate_owned_checks` now expects the rows' worker checks first, and `proof_replaces_a_narrowed_gate_owned_or_covered_check` ignores task-tier entries.
- References: plan-engine.md has a new "Pending task checks" section, linked from the `commands` and `tier` rows. plan-run.md documents where `plan run notes` takes an attempt's checks from.

Clippy's one warning is in `tomlctl/src/io.rs`, which this task does not hold. Besides the checks listed above, I ran every test in plan_emit, plan_run_records, plan_task_check, plan_approve and plan_next* once, to find which expectations the new tier changed. 261 of 262 passed, and I fixed the one failure.
