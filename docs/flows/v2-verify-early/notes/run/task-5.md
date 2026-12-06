Status: done — dotnet test under VSTest and MTP is recognised, its console log and TRX report yield passed and failed ids, and each platform has a narrow rerun

```toml run-note
files_touched = [
  "tomlctl/src/gate/runner/dotnet.rs",
  "tomlctl/src/gate/runner/rerun.rs",
  "tomlctl/tests/fixtures/gate_runner/dotnet/vstest.log",
  "tomlctl/tests/fixtures/gate_runner/dotnet/mtp.log",
  "tomlctl/tests/fixtures/gate_runner/dotnet/vstest.trx",
  "tomlctl/tests/fixtures/gate_runner/dotnet/mtp.trx",
]

[[deviations]]
what = "MTP writes a TRX report through xUnit.net's --report-xunit-trx, not a JUnit report. Both platforms now report as TRX."
why = "xUnit.net v3 4.0 renamed --report-junit to --report-xunit-junit, so either name fails with MTP exit code 5 on one of the two majors. The release notes say --report-xunit-trx is unchanged across both. The TRX reader already exists, and its testName is the display name the console log prints."
means = "action: JUnit for Microsoft.Testing.Platform"

[[deviations]]
what = "The report arguments carry two placeholders, {report_dir} and {report_name}, given as --results-directory {report_dir} plus a file name. A command that sets its own --results-directory gets no report."
why = "MTP takes a report file name only and writes it under the results directory, so one absolute {report} path cannot be passed. VSTest uses the same form, so a run-dir writer fills one pair for either platform. A second --results-directory would conflict with the command's own."
means = ""

[[deviations]]
what = "narrows returns none for every dotnet selection (--filter, --filter-method and the other xUnit.net filters)."
why = "A VSTest filter or an xUnit.net method filter names a fully qualified method. The ids a log or report gives are display names, whose form the test framework decides: xUnit gives Ns.C.M(a: 1), MSTest gives the bare method. Neither doc says how the two relate, so under the constraint the check stays a command."
means = ""

[[deviations]]
what = "Report cases map to ids through a free function, dotnet::report_ids, not an Adapter trait method."
why = "The Adapter trait in runner/mod.rs has no report hook, and that file is not this task's. Adding a hook would also touch the js task's file while it is running."
means = ""

[[deviations]]
what = "The VSTest default rerun adds RunConfiguration.TreatNoTestsAsError=true after --. The MTP rerun puts --filter-method {ids_methods} after --, as one switch with several values. Both new placeholders cut an id at its first ( and name each method once."
why = "VSTest exits 0 when a filter matches no test, so a rerun whose ids match nothing would read as a flaky pass. xUnit.net documents several values per switch, while a repeated switch was never observed. A theory's display name carries arguments that neither FullyQualifiedName nor --filter-method takes."
means = "suggested: {ids_each:--filter-method} for MTP"

[[deviations]]
what = "I did not run the accept check's cargo nextest command in the shared tree. Instead I ran cargo test --lib -- gate::runner::dotnet gate::runner::rerun, plus cargo clippy --all-targets, in a scratch copy of the workspace with its own target dir. In that copy, report.rs had a stand-in Console arm."
why = "The view marks the check Run by: gate with Writes build: yes. The shared tree does not compile at all: report.rs's match lacks the ReportFormat::Console variant that the python task added. That error names no file of this task."
means = "detail: run cargo nextest ... -E 'test(/gate::runner::dotnet::/)' before returning"

[[deviations]]
what = "parallel_safe is true only for a command with --no-build. shares_build_lock is true for both runners."
why = "dotnet test builds through MSBuild unless told not to, and two builds of one solution collide on obj and bin."
means = ""

[[tangential]]
kind = "bug"
area = "tomlctl/src/gate/runner/report.rs"
summary = "parse_report's match does not cover ReportFormat::Console (added in mod.rs for pytest), so the crate fails to compile with E0004"
why = "Every clippy run and the milestone gate fail until an arm is added, for example Console => Ok(Vec::new()) or an error saying a console report has no file"

[[tangential]]
kind = "debt"
area = "tomlctl/src/gate/runner/mod.rs"
summary = "The Adapter trait has no method that maps a report's ReportCase to the runner's TestId, so the list runner cannot dispatch report ids by runner; dotnet exposes report_ids as a free function"
why = "The list runner task maps a [command.report] to ids by the entry's runner, and its files do not include runner/mod.rs"

[[tangential]]
kind = "direction"
area = "tomlctl/src/plan/gate/list.rs"
summary = "dotnet ReportSpec.args carries {report_dir} and {report_name} placeholders that the run-dir writer must fill with the absolute directory and file name of <D>/<id>.report"
why = "Unfilled placeholders would reach dotnet test verbatim"

[[tangential]]
kind = "question"
area = "tomlctl/src/gate/runner/dotnet.rs"
summary = "A DOTNET_TEST_RUNNER in the gate's process environment, rather than in the command's own assignments, is not seen; recognition reads only the command and global.json"
why = "On .NET 11 such an environment would run MTP while the adapter assumes VSTest"

[[checks]]
command = "rustfmt --edition 2024 --check tomlctl/src/gate/runner/dotnet.rs"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check tomlctl/src/gate/runner/rerun.rs"
result = "pass"

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml --all-targets"
result = "fail"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- gate::runner::dotnet gate::runner::rerun (scratch copy)"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-tests=fail -E 'test(/gate::runner::dotnet::/)'"
result = "not-run"

[[sources]]
url = "https://learn.microsoft.com/en-us/dotnet/core/tools/dotnet-test"
query = ""
claim = "global.json test.runner takes Microsoft.Testing.Platform or VSTest, VSTest being the default; from .NET 11 DOTNET_TEST_RUNNER takes either value case-insensitively and overrides global.json, an empty or unrecognised value falling back to global.json"
how_verified = "read the Choose a test runner section of the page (ms.date 2026-11-10)"
fetched_at = 2026-12-07
version = ".NET 10 SDK and later"

[[sources]]
url = "https://learn.microsoft.com/en-us/dotnet/core/tools/dotnet-test-mtp"
query = ""
claim = "MTP mode forwards unrecognised tokens to the test application, and -- marks them unambiguously; --results-directory sets where reports go; --maximum-failed-tests stops the run with exit 13 (.NET 11, MTP 2.4); a run that selects no test exits 8"
how_verified = "read the Options, Forward arguments and Whole-run minimums sections (ms.date 2026-11-19)"
fetched_at = 2026-12-07
version = ".NET 10 SDK and later"

[[sources]]
url = "https://learn.microsoft.com/en-us/dotnet/core/tools/dotnet-test-vstest"
query = ""
claim = "VSTest exits only 0 or 1, exits 0 with a warning when no test matches unless RunConfiguration.TreatNoTestsAsError is true, takes inline RunSettings after --, and writes a TRX log with --logger trx;LogFileName=<f> relative to the results directory"
how_verified = "read the Options, Exit codes and Examples sections (ms.date 2026-11-10)"
fetched_at = 2026-12-07
version = ""

[[sources]]
url = "https://learn.microsoft.com/en-us/dotnet/core/testing/selective-unit-tests"
query = ""
claim = "A VSTest --filter value escapes \\ ( ) & | = ! ~ with a backslash, and a comma in a FullyQualifiedName as %2C; xUnit supports FullyQualifiedName, DisplayName and Traits"
how_verified = "read the Character escaping section"
fetched_at = 2026-12-07
version = ""

[[sources]]
url = "https://xunit.net/releases/v3/4.0.0"
query = ""
claim = "xUnit.net v3 4.0 renamed the MTP report switches -report-junit to -report-xunit-junit (and ctrf, nunit, xunit likewise); -report-xunit-trx and -report-xunit-html are unaffected"
how_verified = "Context7 /websites/xunit_net query on the MTP options"
fetched_at = 2026-12-07
version = "xunit.v3 4.0.0"

[[sources]]
url = "https://xunit.net/docs/getting-started/v3/microsoft-testing-platform"
query = ""
claim = "xUnit.net MTP options: --filter-method takes several values with one switch; --stop-on-fail on|off; report file names must be file names only, written under the results directory"
how_verified = "Context7 /websites/xunit_net query on the MTP options table and its notes"
fetched_at = 2026-12-07
version = "xunit.v3"
```

## What changed

- `tomlctl/src/gate/runner/dotnet.rs`: the `vstest` and `mtp` adapters.
  - **Recognition.** `dotnet test` is recognised. The platform comes from a `DOTNET_TEST_RUNNER=` assignment in the command, else from the first `global.json` at or above the run's start directory (the `cd` dir read from the current one), with comments stripped, else VSTest. An unreadable `global.json`, or one naming an undocumented runner, leaves the command unrecognised.
  - **Scope and selection.** Paths, `--project`, `--solution` and `--test-modules` are the scope's paths. Build options and VSTest RunSettings go to `scope.other`. `--filter`, `--list-tests` and xUnit.net's multi-value filters are the selection.
  - **Stopping early.** `--maximum-failed-tests`, or `--stop-on-fail on`, stops an MTP run early, with no run-everything argument.
  - **Logs.** The summary, failed ids and passed ids port the `extract.sh` dotnet lines. Each platform's result lines are read only when the log holds that platform's summary. I checked that the extractor prints the same summary and ids for both fixtures. `is_pass_line` drops `Passed X [..]` and `passed X (..)` lines.
  - **Reports.** Both platforms report as TRX, and `report_ids` turns TRX cases into passed and failed ids.
  - **Reruns.** VSTest reruns through `--filter {ids_filter:FullyQualifiedName}` with TreatNoTestsAsError set. MTP reruns with `-- --filter-method {ids_methods}`. Neither gives a rerun when an option of unknown arity hides which words are paths.
- `tomlctl/src/gate/runner/rerun.rs`, granted under request Q2 (p1: granted): the placeholders `{ids_methods}` and `{ids_filter:<property>}` are added. Each cuts an id at its first `(`, so `Ns.Calc.Adds(a: 1)` becomes `Ns.Calc.Adds`, and names each method once. The filter form escapes VSTest's operator characters and writes a comma as `%2C`. The existing placeholders are unchanged.
- Fixtures under `tomlctl/tests/fixtures/gate_runner/dotnet/`: a VSTest log and an MTP log, each with an xUnit theory failure `Ns.Calc.Adds(a: 1)`, and one TRX report per platform.

## What stays unverified

No dotnet SDK or xUnit.net v3 package was run. This is backlog B-23a29303.

- **Log formats.** The fixtures are written to the formats `extract.sh` encodes and the docs show. They are not captured from a real run.
- **Rerun forms.** The tests pin how a theory id becomes a method and a filter term. Nothing has checked that `--filter-method 'Ns.Calc.Adds'` selects every row of a theory in a real run, or that several values after one `--filter-method` are accepted.
- **Display names.** A framework or `methodDisplay` setting whose display name is not the fully qualified method breaks the method form. Examples are MSTest's bare method names, or a display name containing `(`. On VSTest a filter that matches nothing then fails through TreatNoTestsAsError, and on MTP through exit 8. A rerun that matches only some ids could still pass.
- **MTP and xUnit.net.** The MTP forms (`--filter-method`, `--stop-on-fail`, `--report-xunit-trx`) are xUnit.net's. Under MSTest or NUnit on MTP, they fail with exit 5 rather than passing silently.

## Checks

- **rustfmt.** Clean on both edited `.rs` files.
- **Clippy in the shared tree.** It fails on one error only: E0004 in `runner/report.rs`. That is another task's file, broken by the `ReportFormat::Console` variant added for pytest.
- **Scratch copy.** In a copy of the workspace with a stand-in `Console` arm and its own target dir, clippy is clean on my files (the only warning is in `io.rs`), and the 23 `gate::runner::dotnet` and `gate::runner::rerun` tests pass. One `cheap` test failed in that copy because of the js worker's in-flight edit of `js.rs`.
- **Gate's nextest check.** Not run: the gate owns it.
