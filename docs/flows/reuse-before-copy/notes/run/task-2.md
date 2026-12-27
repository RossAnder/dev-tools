Status: done — add reasons are read only in `plan/origin.rs`, and repair rows no longer bring a duplicate check to a one-task milestone

```toml run-note
files_touched = [
  "tomlctl/src/plan/origin.rs",
  "tomlctl/src/plan/mod.rs",
  "tomlctl/src/plan/next.rs",
  "tomlctl/src/plan/checkpoint.rs",
  "tomlctl/src/plan/surface_round.rs",
  "tomlctl/src/plan/gate/list.rs",
  "tomlctl/src/plan/gate/verdict.rs",
  "tomlctl/src/plan/lane.rs",
  "tomlctl/src/plan/run_report.rs",
  "tomlctl/src/time.rs",
  "tomlctl/tests/plan_next.rs",
  "claude/skills/tomlctl/references/plan-next.md",
]

[[deviations]]
what = "A reason is read against the milestone asking, so one that names another milestone is a planned row; `several_tasks` used to leave out any reason opening `gate ` or `duplicates `, whatever milestone it named"
why = "Every other scan already matched the milestone, and a loose match would take a planned row's `base schema: ...` for a base fix. Carrying the milestone in the enum was the alternative: it keeps the old count for a fix row moved to another milestone, at the cost of a comparison at every caller"
means = "Behaviour stays as it is, with one exception"

[[deviations]]
what = "All four kinds with a round read it one way, `<n>: ` with a number; the scans differed on malformed reasons"
why = "One reader needs one rule. The visual count took `1:` with no space and a bare `1`, and the gate and look scans refused `01`; the visual count now needs the space, and gate and look now take `01`. No reason form the engine writes is affected"
means = "Behaviour stays as it is, with one exception"

[[tangential]]
kind = "debt"
area = "tomlctl/src/plan/records.rs"
summary = "A stored datetime is still turned into a timestamp inline once, for a run's `started`"
why = "It repeats what `time::instant` now holds, outside this task's files"
proposal = "Call `crate::time::instant` there with `ok_or_else(not_a_stamp)`"

[[tangential]]
kind = "debt"
area = "tomlctl/src/plan/check.rs"
summary = "The test for an add entry, field `*` with an empty `old`, is still written once outside `plan/origin.rs`"
why = "It reads no reason, but it repeats what makes a trail entry an add entry"
proposal = "Use `origin::add_entries` there"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 2"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(a_done_reproduce_fix_round_gives) | test(duplicates_step_never_holds) | test(plan::origin::)'"
result = "pass"
```

## What changed

- `plan/origin.rs` (new): the `Origin` enum with `read`, `of` a row and `is_repair`; `add_entries`,
  `added_rows` and `latest_added`. A gate stopped on purpose is `Gate(None)`. A unit test covers each form.
- `plan/next.rs`, `plan/checkpoint.rs`, `plan/surface_round.rs`, `plan/gate/list.rs`: their own scans
  are gone. `rounds_opened_by` keeps its name and signature; `look_prefix` had no other user and is
  removed. `several_tasks` leaves out every repair row.
- `plan/gate/verdict.rs`: its scan for add entries uses `added_rows` too.
- `time.rs`: `instant`, in place of the five copies.
- `tests/plan_next.rs`: the reproduce fix round test ends at `gate`. The loop over gate and duplicates
  reasons moved into `a_repair_row_sends_a_one_task_milestone_to_its_gate`, which covers every repair
  form, and a second case shows that the rows of a cleanup milestone still count.
- `plan-next.md`: the `duplicates` rule names the repair rows.

The other suites that read these paths (`plan_checkpoint`, `plan_emit`, `plan_view` and the gate
modules' own tests) were not run here; the milestone gate runs them.
