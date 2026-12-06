Status: done — crate compiles; console reports refused; read_report_ids, fill_report_args and ReportFormat::parse exposed

```toml run-note
files_touched = [
  "tomlctl/src/gate/runner/mod.rs",
  "tomlctl/src/gate/runner/report.rs",
  "tomlctl/src/gate/runner/js.rs",
  "tomlctl/src/gate/runner/dotnet.rs",
]

[[deviations]]
what = "fill_report_args writes a single quote in a path as '\\'' (close, escaped quote, reopen) instead of answering none, as fill_rerun does for an id holding a quote; inside a double-quoted placeholder a value holding $, backquote, \", \\ or ! answers none"
why = "The report path is the run directory's absolute path, so a repository under a directory named with an apostrophe would otherwise lose every report id; the '\\'' form is valid POSIX both outside quotes and inside a single-quoted region such as dotnet's 'trx;LogFileName={report_name}'. The constraint allows quoting or none; this quotes wherever it can"
means = "Quote a path as rerun.rs quotes an id it substitutes into a template"

[[deviations]]
what = "Moved js.rs's ReportIds struct into mod.rs as pub(crate) ReportIds {passed, failed} and made the dotnet adapter wrap its (passed, failed) tuple in it"
why = "The trait method and read_report_ids need one return type reachable outside the module; js::report_ids and dotnet::report_ids keep their signatures and outputs"
means = ""

[[tangential]]
kind = "debt"
area = "tomlctl/src/io.rs"
summary = "cargo clippy reports clippy::needless_bool on the if matches!(err.kind(), PermissionDenied | Interrupted) block that returns a bool literal"
why = "One warning on every clippy run of the crate; it is a lint, not a failure, but it adds noise to the per-task clippy the plan introduces"

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml --all-targets"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-tests=fail -E 'test(/gate::runner::/)'"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check tomlctl/src/gate/runner/{report,js,dotnet}.rs; rustfmt --edition 2024 --check < tomlctl/src/gate/runner/mod.rs"
result = "pass"
```

## Exposed functions (for the next milestone's callers)

All in `tomlctl/src/gate/runner/mod.rs`, reached as `crate::gate::runner::…`:

- `pub(crate) fn read_report_ids(runner: &str, path: &Path, format: ReportFormat, root: Option<&str>) -> Result<Option<ReportIds>, ReportError>`
  - `Ok(None)` without reading the file when `format` is `Console` or no adapter owns `runner`, and `Ok(None)` when the owning adapter maps no report (cargo, python). `Err` when the report cannot be read or parsed. `root` is the directory that vitest and jest absolute file paths are made relative to. It is ignored for bun and dotnet.
- `pub(crate) struct ReportIds { pub(crate) passed: Vec<String>, pub(crate) failed: Vec<String> }`: each list sorted and unique. Skipped cases are in neither list.
- `pub(crate) fn fill_report_args(spec: &ReportSpec, path: &Path) -> Option<String>`
  - `{report}` becomes the path, `{report_dir}` its parent and `{report_name}` its file name.
  - A placeholder outside quotes gets a single-quoted value. Inside single quotes a `'` is written `'\''`. Inside double quotes, a value holding `$`, a backquote, `"`, `\` or `!` answers `None`.
  - It also answers `None` when the path is not UTF-8, when a named part is missing, or when the template leaves a quote unclosed. A console spec comes back unchanged.
- `pub(crate) fn ReportFormat::parse(text: &str) -> Option<ReportFormat>`: the inverse of `as_str`.
- `pub(crate) use report::ReportError` re-export, so callers can name the error.

## What changed

- `report.rs`
  - `read_report` refuses `ReportFormat::Console` before reading the path. The error is `Location::File`, with a reason saying the ids are in the runner's log, which `parse_log` reads.
  - `parse_report` gains the missing `Console` arm, with the same refusal, so the crate compiles again.
  - New test: `a_console_report_is_refused_with_a_reason_and_no_read`.
- `mod.rs`
  - The `Adapter` trait gains `report_ids(&self, runner, cases, root) -> Option<ReportIds>`, which defaults to none.
  - Adds `ReportIds`, `ReportFormat::parse`, `read_report_ids` and `fill_report_args`.
  - New tests cover the format round trip, the vitest, jest, bun, vstest and mtp fixtures mapped through `read_report_ids`, console and unmapped runners, argument filling for each adapter's spec, and paths holding a space, `'`, `$` and backquotes.
- `js.rs`: the `ReportIds` struct moved to `mod.rs`, and the adapter implements `report_ids` by calling the existing free function. That function's outputs for its fixtures are unchanged, and its own tests still pass.
- `dotnet.rs`: the adapter implements `report_ids` for vstest and mtp over the existing `report_ids(cases)`, which is unchanged.
