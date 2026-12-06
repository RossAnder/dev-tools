Status: done — read_report reads JUnit, TRX and vitest JSON into raw per-case fields, with no new crate

```toml run-note
files_touched = [
  "tomlctl/src/gate/runner/report.rs",
  "tomlctl/tests/fixtures/gate_runner/report/junit-bun-nested.xml",
  "tomlctl/tests/fixtures/gate_runner/report/junit-escaped.xml",
  "tomlctl/tests/fixtures/gate_runner/report/junit-truncated.xml",
  "tomlctl/tests/fixtures/gate_runner/report/tests.trx",
  "tomlctl/tests/fixtures/gate_runner/report/tests-truncated.trx",
  "tomlctl/tests/fixtures/gate_runner/report/vitest.json",
  "tomlctl/tests/fixtures/gate_runner/report/vitest-truncated.json",
]

[[deviations]]
what = "I did not run the cargo nextest command the detail says to run before returning. It is the task's accept check, and the view marks it Run by: gate with Writes build: yes."
why = "The worker procedure forbids running a gate-owned check that builds: other workers share the build lock. I ran the compile check, which was clippy --all-targets and type-checks the tests, and the rustfmt check. I traced each test against its fixture by hand. The gate's full nextest run covers the check."
means = "detail: run cargo nextest ... -E 'test(/gate::runner::report::/)' before returning"

[[deviations]]
what = "A vitest report that parses but lacks a field is refused with a JSON pointer, such as /testResults/0/assertionResults/0, in place of a byte offset. A JSON syntax error, including truncation, still gives a byte offset, which is converted from serde_json's line and column."
why = "The crate has serde_json but no serde derive. A serde_json::Value carries no source positions, so a missing field has no byte offset to report. A pointer locates it more exactly than an offset would."
means = "detail: an error naming the path and the byte offset"

[[deviations]]
what = "ReportCase also carries JUnit's classname as its own field, beside file, suites, name and outcome. TRX cases have file None and suites empty, because the reader takes only testName and outcome from UnitTestResult, as the detail limits it."
why = "The detail says the reader handles the classname attribute and returns raw fields. Each adapter needs classname to build ids for pytest and jest-style runners."
means = ""

[[deviations]]
what = "Each runner status maps to Passed, Failed or Skipped. TRX: Passed, PassedButRunAborted, Warning and Completed are Passed. Failed, Error, Timeout, Aborted, Disconnected and InProgress are Failed. NotExecuted, Inconclusive, NotRunnable and Pending are Skipped. vitest: skipped, pending, todo and disabled are Skipped. Any other status is refused."
why = "Refusing an unknown status keeps a report the reader cannot follow from silently becoming a pass. Counting InProgress and Disconnected as Failed means an unfinished test is never counted as passed."
means = ""

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml --all-targets"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check tomlctl/src/gate/runner/report.rs"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-tests=fail -E 'test(/gate::runner::report::/)'"
result = "not-run"

[[sources]]
url = "https://github.com/oven-sh/bun/blob/main/docs/test/reporters.mdx"
query = ""
claim = "bun test --reporter=junit by default (junitSuites = nested) gives each describe block its own <testsuite> nested inside its file's <testsuite>; --reporter-junit-suites=flat gives one testsuite per file with names prefixed by block names"
how_verified = "Context7 /oven-sh/bun docs query"
fetched_at = 2026-12-07
version = ""

[[sources]]
url = "https://github.com/vitest-dev/vitest/blob/main/packages/vitest/src/node/reporters/json.ts"
query = ""
claim = "vitest JSON reporter: testResults[].name is the file path, assertionResults[] carry ancestorTitles (outermost first, may include an empty string), title, and status from StatusMap (passed, failed, skipped, pending, todo, disabled)"
how_verified = "Context7 /vitest-dev/vitest docs and source excerpt"
fetched_at = 2026-12-07
version = ""
```

## What changed

- `tomlctl/src/gate/runner/report.rs` now holds `read_report(path, ReportFormat) -> Result<Vec<ReportCase>, ReportError>`. Each `ReportCase` has `file`, `suites` (outermost first), `classname`, `name` and `outcome` (`Passed`, `Failed` or `Skipped`). A `ReportError` names the path and a `Location`, which is a byte offset, a JSON pointer, or the file itself for an I/O error.
- The XML reader is about 200 lines of `xml_events`. It strips a UTF-8 BOM and skips processing instructions, comments, CDATA and text. It refuses any other `<!` markup, which includes a DOCTYPE and its entity declarations. It refuses mismatched or unclosed tags, a second root, text outside the root, unquoted, unclosed or repeated attributes, a `<` inside an attribute value, and unknown entity references. It reads tag names by their local part, so namespace prefixes are dropped. In attribute values it unescapes the five predefined entities and decimal and hex character references, and normalises literal tabs and line breaks to spaces.
- The JUnit walker requires a `testsuites` or `testsuite` root. It collects the names of the enclosing `testsuite` elements. A case takes its `file` from its own `file` attribute, or else from the nearest suite that names one. A direct `failure` or `error` child marks the case failed, a `skipped` child marks it skipped, and a failure wins over a skip. The TRX walker requires a `TestRun` root and reads every `UnitTestResult`. vitest JSON is walked as a `serde_json::Value`.
- Unit tests sit in the same file under `gate::runner::report::tests`. They cover a nested JUnit report as bun writes it, a pytest-style JUnit with escaped single- and double-quoted attributes, char references and a multi-line attribute, a truncated JUnit (refused at its end offset, with the path in the message), a TRX report and a truncated TRX, a vitest JSON report and a truncated one, a missing vitest field, a DOCTYPE, an unknown entity, crossed tags, an unquoted value and trailing text, a report of the wrong format, and a BOM with namespace prefixes.
- Fixtures are under `tomlctl/tests/fixtures/gate_runner/report/`.

`tomlctl/Cargo.toml` is unchanged. The only crates used are `memchr` and `serde_json`, which were already dependencies. The `after:` premise held when I checked it, with rc 0.

Clippy reports one warning, and it names only `tomlctl/src/io.rs`, which this task does not hold. The narrow test was not run because it is gate-owned (see the deviations). I traced each test's expected values against its fixture by hand.
