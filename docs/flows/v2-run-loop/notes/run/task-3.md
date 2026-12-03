Status: done — gate-list carries rerun, lock and base from the milestone row, and plan check reports plan/gate-meta-unknown

```toml run-note
files_touched = ["tomlctl/src/plan/gate/list.rs", "tomlctl/src/plan/emit.rs", "tomlctl/src/plan/check.rs", "tomlctl/tests/plan_emit.rs", "tomlctl/tests/plan_check.rs", "claude/skills/tomlctl/references/plan.md", "claude/skills/tomlctl/references/plan-engine.md"]

[[deviations]]
what = "rerun and lock are copied in gate_sets (gate/list.rs) rather than in the gate_list emitter"
why = "gate_sets builds commands and held, and carried is split from commands, so one copy there covers all three entry lists; the emitter only adds base"
means = ""

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml --all-targets"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check on the edited files (stdin form for check.rs)"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-tests=fail -E 'test(/^plan_emit::gate_meta_/)'"
result = "not-run"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-tests=fail -E 'test(/^plan_check::gate_meta_unknown_/)'"
result = "not-run"
```

## What changed

The `after:2` premise (`gate_reruns` in tasks/schema.rs) passed before any edit. The uncommitted edits already in emit.rs, plan.md and gate/ came from tasks 1 and 2, and I worked on top of them.

- `tomlctl/src/plan/gate/list.rs`: `gate_sets` copies `rerun` from `gate_reruns` and `lock` from `gate_locks` onto each `commands` or `held` entry whose `command` equals the stored gate. So `carried` entries keep them too. Nothing is added when the milestone has no metadata.
- `tomlctl/src/plan/emit.rs`: `gate_list` prints `base: {links, copies}` when `base_links` or `base_copies` is non-empty. The doc comment now says so. rustfmt was applied to this leaf file.
- `tomlctl/src/plan/check.rs`: `milestone_findings` reports `plan/gate-meta-unknown` (error, string literal on the `class:` field) for each `gate_reruns[i]` or `gate_locks[i]` whose gate is not one of the milestone's gates.
- `claude/skills/tomlctl/references/plan.md`: added a row for the new class to the check classes table.
- `claude/skills/tomlctl/references/plan-engine.md`: under `plan emit gate-list`, the opening line now covers `base` and states that output does not change without metadata. Added rows for `rerun`/`lock` and `base`.
- Tests: `plan_emit::gate_meta_rerun_and_lock_are_copied_onto_the_entry_they_name`, `gate_meta_base_prints_links_and_copies` and `gate_meta_absent_leaves_the_list_unchanged`, plus `plan_check::gate_meta_unknown_is_an_error_for_a_rerun_or_lock_naming_no_gate`.

The two nextest accept checks are `Run by: gate`, so I did not run them. Clippy's only warning is a collapsible `if` in `tomlctl/src/gate/base.rs`. That file belongs to a sibling task (the gate group), not this one.
