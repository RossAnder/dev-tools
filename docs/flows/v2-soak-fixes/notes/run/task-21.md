Status: done — dotnet TRX reports go to a per-command directory read whole, and a rerun is flaky only when it passes every failed id

```toml run-note
files_touched = ["tomlctl/src/gate/runner/dotnet.rs", "tomlctl/src/gate/runner/report.rs", "tomlctl/src/gate/run_list.rs", "tomlctl/src/plan/gate/run_dir.rs"]

[[deviations]]
what = "Only a TRX report gets the `<id>.reports` directory; JUnit and vitest reports keep the one file `<id>.report`"
why = "Only dotnet writes one report per project; the other runners take one output file through `{report}`, and tomlctl/tests/plan_emit.rs (not this task's file) pins `c1.report` as the vitest report path"
means = "Give each command a report directory <D>/<id>.reports"

[[deviations]]
what = "`{report_name}` fills as the id by filling the report arguments against `<D>/<id>.reports/<id>`; list.toml `report.path` is the directory itself"
why = "fill_report_args lives in gate/runner/mod.rs, outside this task's files, and takes `{report_dir}` and `{report_name}` from a path's parent and file name; this gives `--results-directory <D>/<id>.reports --logger 'trx;LogFilePrefix=<id>'` without changing it"
means = "inject VSTest --results-directory with LogFilePrefix"

[[deviations]]
what = "The report ids are added to the log's ids (failed = report plus log) only for TRX reports; other formats still replace the log's ids with the report's"
why = "The union is the dotnet rule; for the other runners, an id written differently in the log and in the report would be counted twice. The choice is easy to undo"
means = "take failed ids as the report's plus the log's"

[[deviations]]
what = "The flaky rule (every originally failed id among the rerun's passed ids, else passed_any when the rerun gives no ids) applies to every runner, not only dotnet"
why = "The rerun judgement in run_list.rs is shared by all runners; the existing libtest flaky integration test still holds under the rule"
means = "call a rerun flaky only when every originally failed id passed in it"

[[deviations]]
what = "Report arguments go into the rerun only for a TRX report on a command with no `[[gate]]` entry, and not when the rerun already names `--results-directory`. The rerun writes to the same directory, and the first run's report is moved aside to `<path>.first` before the rerun"
why = "ListEntry has one report path, and gate/run_dir.rs, which owns it, is outside this task's files; moving the first report aside keeps it as evidence, the way `.first.log` is kept"
means = "inject the report arguments into the rerun"

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 21"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/a_vstest_rerun_of_a_solution_or_several_projects/)'"
result = "pass"

[[sources]]
url = "https://github.com/microsoft/vstest/blob/main/docs/RFCs/0029-Dotnet-Test-MultiTarget-Project-Trx-Logger.md"
query = ""
claim = "VSTest's TRX logger takes `LogFilePrefix=<prefix>` and appends the target framework and a timestamp, so each project and framework of a solution writes its own file in one results directory, where `LogFileName` gives every project the same file"
how_verified = "Context7 /microsoft/vstest query on the trx logger LogFilePrefix parameter"
fetched_at = 2026-12-09
version = ""

[[sources]]
url = "https://github.com/microsoft/testfx/blob/main/docs/affected-test-selection.md"
query = ""
claim = "Microsoft.Testing.Platform's `--ignore-exit-code` (or TESTINGPLATFORM_EXITCODE_IGNORE) ignores exit code 8, zero tests ran, and the run then exits 0; it does not hide failed tests or session failures"
how_verified = "Context7 /microsoft/testfx query on --ignore-exit-code and exit code 8"
fetched_at = 2026-12-09
version = ""
```

## What changed

- `tomlctl/src/gate/runner/report.rs`: `read_report` reads a directory as every file of the format's extension directly inside it (`*.trx` for TRX), in file-name order, and joins their cases. A directory with no such file, or with one file that cannot be read, is an error, so the log's ids stand.
- `tomlctl/src/gate/runner/dotnet.rs`:
  - VSTest's report arguments are now `--results-directory {report_dir} --logger 'trx;LogFilePrefix={report_name}'`.
  - MTP's are `--results-directory {report_dir} --report-xunit-trx`, with no fixed file name.
  - The MTP default rerun appends `--ignore-exit-code 8` after `--`, unless the command already gives its own `--ignore-exit-code`.
  - The VSTest default rerun drops `RunConfiguration.TreatNoTestsAsError` when the run covers several projects. That is the case when the command names more than one path, names a `.sln`, `.slnx` or `.slnf`, or runs in a directory that holds a solution file (the start directory when no path is named).
- `tomlctl/src/plan/gate/run_dir.rs`:
  - A TRX entry's `report.path` is `<D>/<id>.reports`, and its script's arguments fill `{report_dir}` with that directory and `{report_name}` with the id.
  - The entry's rerun gets the same report arguments through `insert_args` (`rerun_with_report`).
- `tomlctl/src/gate/run_list.rs`:
  - Each attempt clears the report path, removing a directory and everything in it.
  - `read_facts` adds a TRX report's failed and passed ids to the log's, with failed winning.
  - Before a rerun, the first run's report is moved to `<path>.first`, and the rerun's facts are read with its own report.
  - `rerun_is_flaky` replaces `code == 0 && passed_any`.

Tests added: `a_report_directory_yields_the_ids_of_every_trx_per_project`, `the_mtp_exit_8_of_a_project_without_the_failed_tests_is_ignored_in_a_solution_rerun` and `a_vstest_rerun_of_a_solution_or_several_projects_lets_a_project_run_no_test` (dotnet.rs); `an_mtp_exit_8_project_without_the_failed_ids_leaves_the_rerun_flaky` (run_list.rs); `run_dir_gives_a_trx_per_project_report_a_directory_its_rerun_writes_to` (plan/gate/run_dir.rs). The accept filter selects every one of them except the VSTest solution test, which was run by hand with a narrow nextest filter and passed. The existing dotnet report-argument and MTP-rerun tests were updated to the new text.

The task check passed. Its rustfmt fix form reformatted run_list.rs and dotnet.rs.
