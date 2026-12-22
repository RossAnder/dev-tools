Status: done — one deferred-milestone lookup on the store, and the missing-precedent warning now reaches a milestone being elaborated

```toml run-note
files_touched = [
  "tomlctl/src/plan/check.rs",
  "tomlctl/src/plan/check/generated_outputs.rs",
  "tomlctl/src/tasks/schema.rs",
  "tomlctl/tests/plan_check.rs",
  "tomlctl/README.md",
  "claude/skills/tomlctl/references/plan.md",
  "claude/skills/tomlctl/references/capabilities.md",
  "claude/skills/plan-engine/references/elaborate.md",
]

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 66"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^plan_check::spec_no_precedent/) | test(/^plan_check::.*(deferred|generated)/)'"
result = "pass"
```

## What changed

- `tomlctl/src/tasks/schema.rs`: `Store::in_deferred_milestone` holds the lookup.
- `tomlctl/src/plan/check.rs`: `spec_findings` and `no_precedent_findings` call it in place of their own forms. `no_precedent_findings` now takes the plan and runs on every plan: before approval on rows of milestones that are not deferred, as before; after approval only on rows of a milestone in `stage::elaborating`, deferred or not.
- `tomlctl/src/plan/check/generated_outputs.rs`: calls the same method.
- `tomlctl/tests/plan_check.rs`: a new case covers an approved plan with `elaborate:A` open (warns, deferred or upfront), closed (clean) and another milestone's run open (clean). `deferring` and `approved_plan` are helpers shared with the existing case.
- `plan.md`, `capabilities.md`: the class and feature rows say when the warning is raised.
- `elaborate.md`, section 4a: says how each such warning is settled.
- `tomlctl/README.md`: its feature row repeated the old rule. Request Q3 asked for the file; ruled `granted`, that row only.

`tomlctl/src/plan/stage.rs` is in the task's files but needed no edit: `elaborating` is already visible to `plan::check`.

The tests were run by hand because the task check runs no integration test. The finding-reproduction accept check is the gate's and was not run here.
