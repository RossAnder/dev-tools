Status: done — a dropped milestone's gate probes are skipped, and the four cleanups are made; the two new integration tests have not compiled or run, because `tomlctl/tests/plan_checkpoint.rs` does not compile

```toml run-note
files_touched = [
  "tomlctl/src/plan/probes.rs",
  "tomlctl/src/plan/milestone.rs",
  "tomlctl/src/plan/checkpoint.rs",
  "tomlctl/src/plan/lane.rs",
  "tomlctl/src/plan/drop.rs",
  "tomlctl/src/tasks/schema.rs",
  "tomlctl/src/cli/dispatch/tests/lint.rs",
  "tomlctl/tests/plan_probes.rs",
  "tomlctl/tests/plan_run_records.rs",
  "claude/skills/tomlctl/references/plan-probes.md",
]

[[provides]]
symbol = "tasks::schema::ELABORATION_FIELD"
path = "tomlctl/src/tasks/schema.rs"
use = "the trail field of a milestone deferred, elaborated or dropped"
changed = ""
owns = "the trail key and field of a milestone"

[[reuse]]
need = "whether a milestone is finished by a drop"
found = "tomlctl/src/tasks/schema.rs Store::finished_by_drop"
did = "called"

[[reuse]]
need = "a home for the elaboration trail field"
found = "tomlctl/src/tasks/schema.rs, beside MILESTONE_FIELD"
did = "extended"

[[reuse]]
need = "listing the saved Workflow scripts in a test"
found = "tomlctl/src/cli/dispatch/tests/lint.rs command_lint_workflow_scripts"
did = "called"

[[tangential]]
kind = "defect"
area = "tomlctl/tests/plan_checkpoint.rs"
summary = "in direction_lists_an_agreed_milestone_whose_work_is_gone, a Rust block expression sits directly inside json!([...]), which the macro reads as a JSON object, so the whole `it` test binary fails to compile"
why = "no integration test can run, so the milestone gate fails; the row that holds the file is already done"
proposal = "bind the milestone:G entry with a let before the json! call and name the variable in the array"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 108"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(=plan_probes::a_stored_id_the_rule_refuses_blocks_gate_probes_until_its_milestone_is_dropped) + test(=plan_run_records::a_gate_run_of_a_stored_id_the_rule_refuses_is_refused) + test(=plan_probes::gate_probes_emit_and_record)'"
result = "not-run"
```

## What changed

- `tomlctl/src/plan/probes.rs`: `gate_milestones` leaves out every milestone `Store::finished_by_drop`
  holds for, so `--emit --gates` and `--record --gates` skip the same ones. Naming a dropped milestone
  with `--milestone` now covers no probe.
- `tomlctl/src/tasks/schema.rs`: `ELABORATION_FIELD`, used in `plan/checkpoint.rs`, `plan/lane.rs`,
  `plan/drop.rs` and `plan/milestone.rs`. Its value is the string they held, so users of the schema see
  no change.
- `tomlctl/tests/plan_probes.rs`: the two repeated healthy-forward tests are gone. One new test holds
  both the refusal of a stored malformed id by `--emit --gates` and what follows its drop, since the
  two findings ask for the same seed and the same first assertion.
- `tomlctl/tests/plan_run_records.rs`: `plan run gate` on a stored malformed id is refused and leaves
  `plan.toml` unchanged.
- `tomlctl/src/cli/dispatch/tests/lint.rs`: `workflow_scripts_hold_the_milestone_id_rule`, which the
  task check ran.
- `claude/skills/tomlctl/references/plan-probes.md`: says which milestones `--emit --gates` covers.

## What was not checked

The narrow test run was tried twice and stopped both times at the compile error in
`tomlctl/tests/plan_checkpoint.rs`, a file this task does not hold. The error comes at macro expansion,
so the two new integration tests have not been type-checked either. The lint in the task check does
not build the test targets, which is why it passes.

In their place both scenarios were replayed by hand in a scratch store, with the debug binary built
after the source edits. `plan probes --emit --gates` and `plan run gate` each refused `v1.2` with kind
`validation` and the drop advice, and `plan.toml` did not change. After `plan milestone drop`, the
unscoped emit printed only `B:0`, and recording that capture stored `holds`.
