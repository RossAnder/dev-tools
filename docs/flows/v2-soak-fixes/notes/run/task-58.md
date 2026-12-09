Status: done — the probe test's gates config now gives its cheap `true` gate a files form, so plan check is clean again

```toml run-note
files_touched = ["tomlctl/tests/plan_probes.rs"]

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 58"
result = "pass"
```

## What changed

`tomlctl/tests/plan_probes.rs`: in `re_probing_leaves_a_finished_rows_verdict_in_place_and_plan_check_clean`, the fixture's `.claude/gates.toml` entry for `^true$` now declares `files = "true"` and `paths = ["**/*"]`. The test's subject, re-probing a finished row, is unchanged.

`tomlctl/src/plan/check.rs` is unchanged. The constraint's first branch did not apply. `true` does not reach `plan/gate-no-files-form` because an unrecognised command defaults to the cheap tier. The fixture's own `[[gate]]` entry explicitly tiers it `cheap` and gives it no `files` form, and that is exactly the case the warning is meant to catch. Narrowing the warning would have been wrong, so the fixture took the constraint's second branch: a gate the warning rightly ignores. The uncommitted `plan/gate-no-files-form` code and tests already in `check.rs` come from the task that added the warning, and this task left them as they were.

The task check ran 6 checks and all passed, both accept checks among them: the re-probe test and the `gate_no_files_form` tests. I did not make the extra pre-edit call. The outcome names a finding the test reports, not a crash the reproducer must show first, and the reason it failed was clear from reading the code.
