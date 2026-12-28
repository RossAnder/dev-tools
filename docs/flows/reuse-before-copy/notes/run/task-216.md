Status: done — added the failed-write test and corrected the transcript fixture's doc

```toml run-note
files_touched = ["tomlctl/tests/output_options.rs"]

[[reuse]]
need = "give a fixture tree a plan flow that `plan progress` can read"
found = "tomlctl/tests/output_options.rs open_plan"
did = "called"

[[tangential]]
kind = "defect"
area = "tomlctl/tests/output_options.rs"
summary = "The `plan progress` case of `a_bad_select_leaves_the_written_file_alone` runs on `fixture()`, which holds no plan.toml for `plan-fixture`, so the verb fails before it shapes the report"
why = "That case passes whether or not a refused output option leaves the progress feed alone"
proposal = "Call `open_plan` for `PLAN_SLUG` in that test, and assert that stderr names the refused selection"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 216"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^output_options::(a_failed_write_prints_no_report|a_bad_select_leaves_the_written_file_alone)$/)'"
result = "pass"
```

## What changed

`tomlctl/tests/output_options.rs`:

- New test `a_failed_write_prints_no_report`: a directory at the progress feed's path makes `plan progress` fail, with stdout empty and stderr naming `progress.json`. It calls `open_plan` on the fixture, because `fixture()` alone has no plan flow for the verb to read.
- The doc of `TRANSCRIPTS` now says `agents audit` reports the whole-crate test by default and not the recursive grep.

The last task check exited 0 but reported its lint as noise: the crate did not compile because of an in-flight edit in `tomlctl/src/agents/audit.rs`, a file another task holds. The two tests were run by hand afterwards, once the crate compiled again, and both passed.
