Status: done — task-check prints a message on no_checks, and plan check warns plan/gate-no-files-form on a cheap gate with no files form

```toml run-note
files_touched = ["tomlctl/src/plan/task_check.rs", "tomlctl/src/plan/check.rs", "claude/skills/tomlctl/references/plan.md", "claude/skills/tomlctl/references/plan-task-check.md", "tomlctl/tests/plan_check.rs"]

[[deviations]]
what = "Edited tomlctl/tests/plan_check.rs, outside the task's files, under granted request Q10"
why = "gate_stops_early_is_quiet_for_a_run_everything_suite_or_a_cheap_tool asserted a clean report over cargo clippy and cargo fmt gates with no gates config, which the new warning now reports"
means = ""

[[deviations]]
what = "The warning fires on any gate the runner module or its [[gate]] entry tiers cheap, with no tool-kind distinction among format, lint and type-check"
why = "Tier::Cheap is the one signal the runner gives; every cheap tool it knows is one of those three kinds, and a [[gate]] entry that sets tier cheap is the project declaring the same"
means = ""

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 30"
result = "pass"
```

## What changed

- `tomlctl/src/plan/task_check.rs`: when the run's outcome is `no_checks`, the printed object carries a `message` saying no check ran and that a gate's files form, with its paths, is declared in `.claude/gates.toml` (`outcome_message`). The exit stays 0. Unit test `no_checks_reported_with_a_message_naming_the_gates_config`.
- `tomlctl/src/plan/check.rs`: `gate_findings` adds the warning `plan/gate-no-files-form` for each gate of a milestone that is not deferred, which `runner::recognise` tiers `Cheap` and which has no `[[gate]]` entry with a `files` form. The module header lists the class. Unit tests `gate_no_files_form_warns_on_a_cheap_gate_until_its_files_form_is_declared` and `gate_no_files_form_is_quiet_for_a_suite`.
- `tomlctl/tests/plan_check.rs` (request Q10, item p1 granted): the cheap-tool half of the gate-stops-early quiet test now asserts only that `plan/gate-stops-early` is absent. Added `gate_no_files_form_fires_on_a_cheap_gate_until_the_config_declares_one`.
- `claude/skills/tomlctl/references/plan.md`: added a row for `plan/gate-no-files-form`. `plan-task-check.md`: documents `message` on `no_checks`, and that `plan check` warns about this case before approval.

## Checks

On the first task-check call, the workspace clippy failed with E0063 in `tomlctl/src/plan/gate/run_dir.rs`, which a sibling worker was still editing. The accept tests passed in that same call: 4 of 4. On the second call clippy passed and the call exited 0. The `cli::dispatch::tests` narrow check was `not_run` with reason `lock` on that call, but it passed on the first call after the plan.md edit.
