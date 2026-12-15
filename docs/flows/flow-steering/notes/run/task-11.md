Status: done — plan check holds milestones to the brief's criteria, and plan gate prints what each milestone serves

```toml run-note
files_touched = [
    "tomlctl/src/plan/check/serves.rs",
    "tomlctl/src/plan/check.rs",
    "tomlctl/src/plan/approve.rs",
    "claude/skills/tomlctl/references/plan.md",
    "tomlctl/tests/plan_check.rs",
    "tomlctl/tests/plan_approve.rs",
    "tomlctl/tests/plan_lifecycle.rs",
    "tomlctl/tests/plan_probes.rs",
]

[[deviations]]
what = "A brief whose Success criteria section is missing or empty raises none of the three classes"
why = "`plan/brief-section-empty` already reports it as an error; the alternative repeats that one fault once per milestone"
means = "none named"

[[deviations]]
what = "`plan gate` gains a `milestones` array and keeps `deferred_milestones`"
why = "Existing readers use `deferred_milestones`; widening only that list would leave out what the other milestones serve"
means = "none named"

[[deviations]]
what = "`reason` in the `milestones` array is empty unless the milestone is deferred"
why = "Elaborating a milestone leaves its old defer reason stored, and printing it would say a milestone waits when it does not"
means = "none named"

[[tangential]]
kind = "debt"
area = "tomlctl/src/plan/stage.rs"
summary = "`remedy` does not map `plan/serves-unknown` to `plan milestone update`, so `plan stage` suggests `plan check` for it"
why = "The other milestone-field error, `plan/deferred-no-reason`, names the verb that clears it"

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 11"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast -E 'test(/^(plan_check|plan_approve|plan_lifecycle|plan_probes)::/) | test(/^plan::check::/)'"
result = "pass"
```

## What changed

- `check/serves.rs` (new): reads criterion ids from the Success criteria bullets that open `S<n>:`, skipping fenced blocks and HTML comments, and raises `plan/milestone-unserved` (warning), `plan/serves-unknown` (error) and `plan/criteria-unnumbered` (warning). An approved plan whose brief numbers no criterion gets none of them. An approved plan with a numbered brief is still checked. The match is strict: a bold id, `- **S1:** ...`, does not count as numbered.
- `check.rs`: runs the new check and lists the two warnings in its header.
- `approve.rs`: `plan gate` prints `milestones`, each with `id`, `goal`, `serves`, `support`, `state` and `reason`, before `deferred_milestones`.
- `references/plan.md`: the three class rows and the new gate key.
- `plan_check.rs`, `plan_approve.rs`: the three accept tests. The shared check fixture now numbers its criterion and its milestones serve it, so the cases that expect no finding still do.
- `plan_lifecycle.rs`, `plan_probes.rs`: fixtures only. The brief numbers its criterion and the milestones serve it; the asserted findings are unchanged.

## Request

Q2 asked for `tomlctl/tests/plan_lifecycle.rs` and `tomlctl/tests/plan_probes.rs`, where one test each asserted the exact findings and failed on the new warnings. Both were granted, for the fixtures only.

## Checks

The last test run passed 242 of 242. An earlier run, before the two granted edits, also covered the plan view, stage, milestone, drift, output-options and flow-tracking tests and the `plan` unit tests: 688 of 690 passed, and the two failures were the ones the request fixed.
