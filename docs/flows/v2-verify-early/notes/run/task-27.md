Status: done — the three v2 carriers require the new capabilities and CLAUDE.md describes the task check, the list runner and .claude/gates.toml

```toml run-note
files_touched = ["claude/commands/implement-v2.md", "claude/commands/apply-v2.md", "claude/commands/plan-v2.md", "CLAUDE.md"]

[[deviations]]
what = "Kept the sentence that a gate's rerun: keeps the raw cargo command with --exact {ids}, attached to the replacement for the covered_by sentence"
why = "The detail replaces only the covered_by sentence; the rerun field is still part of a gate declaration, so dropping it would lose a live rule"
means = ""

[[checks]]
command = "grep -q 'plan_task_check' claude/commands/implement-v2.md && grep -q 'plan_task_check' claude/commands/apply-v2.md && grep -q 'gates_config' claude/commands/plan-v2.md && grep -q 'plan task-check' CLAUDE.md && grep -q 'gates.toml' CLAUDE.md"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"

[[checks]]
command = "tomlctl capabilities --require gates_config,gate_runner,gate_run_list,gate_base_overlay,plan_gate_proofs,plan_task_check,plan_view_latest_holder,plan_request_declared_configs"
result = "pass"

[[checks]]
command = "tomlctl plan task-check --slug v2-verify-early --task 27"
result = "pass"
```

## What changed

- `claude/commands/implement-v2.md` and `claude/commands/apply-v2.md`: the pre-flight `--require` list gains `gates_config`, `gate_runner`, `gate_run_list`, `gate_base_overlay`, `plan_gate_proofs`, `plan_task_check`, `plan_view_latest_holder` and `plan_request_declared_configs`, appended in the same order to both, so apply-v2 stays a superset of implement-v2. The installed tomlctl 0.30.0 reports all eight.
- `claude/commands/plan-v2.md`: the list gains `gates_config` and `plan_gate_proofs`.
- `CLAUDE.md`:
  - Developer setup (hook gate steps paragraph): the `covered_by` sentence is replaced. An accept check is now written as its narrow command and the gate list derives its proof. The paragraph also says once that `.claude/gates.toml` declares this repository's gates for the v2 engines, and that a milestone's own edit to it applies from the next milestone.
  - Build discipline, Sub-agents: a v2 worker runs nothing by hand and ends with `tomlctl plan task-check`. That call runs the format and lint forms, applies formatting, and runs the task's own tests under a short build-lock hold. Its compile and lint check is the clippy form `.claude/gates.toml` declares, and it never edits formatting by hand. Two sentences are gone: the one about a worker-run building check needing the pool to itself, and the one saying a v2 worker runs the dispatch tests itself. The second is replaced by the statement that the check is declared in `.claude/gates.toml` and the task check runs it. The rustfmt guidance for other sub-agents stays.
  - Implement v2, Gate and commit: the orchestrator writes the run directory with `plan emit gate-list --run-dir`, runs `gate run-list` in the background and reads its compact result. The list is tiered, with proofs, and the `verification` agent now serves only the v1 carriers. `run-list` is added to the `tomlctl gate` verb list.
  - Implement v2, Deploy: the pre-flight list names the new capabilities.

`.claude/gates.toml` does not exist in the tree yet. It is a sibling's file, so CLAUDE.md names it ahead of its landing.
