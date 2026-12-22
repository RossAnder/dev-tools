Status: done — `plan check` warns `plan/spec-no-precedent` on unapproved lite and deep rows that name no precedent

```toml run-note
files_touched = [
  "tomlctl/src/plan/check.rs",
  "tomlctl/tests/plan_check.rs",
  "tomlctl/tests/plan_lifecycle.rs",
  "claude/skills/tomlctl/references/plan.md",
]

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 5"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^plan_lifecycle::/)'"
result = "pass"
```

## What changed

- `tomlctl/src/plan/check.rs`: a new pass, `no_precedent_findings`, runs inside the existing
  `plan.approvals.is_empty()` block. It gives one warning per row whose milestone is not deferred,
  whose spec executor is `lite` or `deep`, and whose `precedent` holds no non-blank entry. The task
  detail allowed either passing the approval state into `row_spec_findings` or a pass of its own;
  the pass of its own leaves that function's six arguments alone. The class is in the module doc list.
- `tomlctl/tests/plan_check.rs`: three `spec_no_precedent` tests cover the deep, lite, blank-entry,
  path, free-text, tool, deferred and approved cases. The existing fixtures name no executor, so
  none of them needed a precedent.
- `claude/skills/tomlctl/references/plan.md`: the class row, saying what satisfies it.
- `tomlctl/tests/plan_lifecycle.rs`: a precedent on the lite and the deep fixture spec, because the
  test asserts an exact class list on a plan not yet approved.

`plan stage` blocks only on errors and `plan/probe-absent`, and `plan approve` refuses only on
errors, so the warning blocks neither.

## Request

Q1: path `tomlctl/tests/plan_lifecycle.rs`, ruled `granted` by the orchestrator.
