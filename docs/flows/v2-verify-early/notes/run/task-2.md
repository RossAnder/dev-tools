Status: done — tomlctl/src/gate/runner/ holds recognise, narrows, parse_log, default_rerun, the cargo adapter, the cheap tools and the moved rerun fill; list.rs and record.rs call it

```toml run-note
files_touched = [
  "tomlctl/src/gate/runner/mod.rs",
  "tomlctl/src/gate/runner/cargo.rs",
  "tomlctl/src/gate/runner/cheap.rs",
  "tomlctl/src/gate/runner/rerun.rs",
  "tomlctl/src/gate/runner/js.rs",
  "tomlctl/src/gate/runner/python.rs",
  "tomlctl/src/gate/runner/dotnet.rs",
  "tomlctl/src/gate/runner/report.rs",
  "tomlctl/src/gate/mod.rs",
  "tomlctl/src/plan/gate/list.rs",
  "tomlctl/src/plan/gate/record.rs",
  "tomlctl/tests/fixtures/gate_runner/cargo/nextest.log",
  "tomlctl/tests/fixtures/gate_runner/cargo/libtest.log",
]

[[deviations]]
what = "narrows takes a third argument, the GatesConfig: narrows(check, gate, &GatesConfig)"
why = "narrows has to recognise both commands, and recognise consults the gates config first; reading the config inside narrows would make the module read files on every call"
means = "design/verify.md#runner-module: narrows(check, gate) -> Option<Pattern>"

[[deviations]]
what = "LogFacts gains a binaries map (test name to the nextest binary ids it ran under), and Pattern::matches answers Option<bool>, none when an id lacks a field the pattern needs"
why = "failed and passed ids stay bare test names so they match what extract.sh prints and what {ids} reruns take, but binary() and package() can only be judged against a binary id; the tri-state lets a caller fail closed on a passed id and open on a failed one"
means = "design/verify.md#runner-module: LogFacts {summary, failed, passed, flaky_markers, passed_any, paths}"

[[deviations]]
what = "The 'gate followed by more words' form reaches the adapter as an extra-words argument; the cargo adapter still requires an equal scope, so for cargo it adds nothing beyond the same-scope rule"
why = "for cargo the extra words parse into the same scope and selection fields, so equal scope already covers it; a wrapped command declared in the gates config, which the js adapter will meet, is where the extra words matter"
means = "design/verify.md#runner-module: same runner and scope, or check is gate followed by a space and more words"

[[deviations]]
what = "A check holding an expansion ($, a backquote, an unquoted glob character, a brace or a leading ~) past its cd prefix is also never narrowed, beside the listed shell operators"
why = "the words the shell would run are then unknown, so a translation would be a guess"
means = "detail: never narrowed for &&, ||, ;, | or a redirect other than 2>&1"

[[deviations]]
what = "Pattern renders as nextest filterset text with an explicit matcher prefix on every predicate (test(~a), binary(#it)) and Pattern::parse reads it back; Field also has a File variant for the js adapter's file selections"
why = "the gate list must write a proof's pattern as text and the gate record must read it back; a filterset is the one form the plan's checks already use, and the explicit prefix removes the default-matcher ambiguity the nextest reference warns about"
means = "design/verify.md#gate-list: proofs [{task, accept, gate, pattern}]"

[[deviations]]
what = "without_passes in plan run gate picks the adapter from recognise over the command with the working tree's gates config, read leniently (a malformed file reads as empty)"
why = "the config only chooses which pass lines leave a kept tail, so it must never refuse a record; for every cargo or unrecognised command the kept tail is byte-identical to today's"
means = "detail: without_passes asks the command's adapter whether a line reports a passing test"

[[tangential]]
kind = "question"
area = "claude/agents/verification.md"
summary = "extract.sh lists nextest FLAKY lines among the failed ids, so a test that passed on retry is a failed id; parse_log ports this as is"
why = "the gate record's proof rule (no failed id matches) would then count a flaky pass against a proof; the list runner or the record may want to drop ids whose final status is FLAKY"

[[tangential]]
kind = "debt"
area = "tomlctl/src/io.rs"
summary = "cargo clippy reports 'this if guard returns a bool literal and is followed by another' in io.rs around the PermissionDenied / Interrupted match"
why = "a clippy warning in a file no task of this milestone holds; a gate that denies warnings would fail on it"

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml --all-targets"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-tests=fail -E 'test(/gate::runner::/) | test(/plan::gate::/)'"
result = "pass"

[[checks]]
command = "test \"$(grep -rl 'fn escape_regex' tomlctl/src | wc -l)\" = 1 && grep -q 'fn escape_regex' tomlctl/src/gate/runner/rerun.rs"
result = "pass"

[[checks]]
command = "grep -q 'fn recognise' tomlctl/src/gate/runner/mod.rs && grep -q 'fn narrows' tomlctl/src/gate/runner/mod.rs && grep -q 'fn parse_log' tomlctl/src/gate/runner/mod.rs && grep -q 'fn default_rerun' tomlctl/src/gate/runner/mod.rs"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check on each edited .rs file (stdin form for gate/mod.rs)"
result = "pass"

[[sources]]
url = "https://github.com/nextest-rs/nextest/blob/main/site/src/docs/filtersets/reference.md"
query = ""
claim = "nextest filterset default matchers: test() defaults to contains (~), package() and binary() default to glob (#); = is equality, ~ contains, /re/ matches any part (regex crate), #glob the full name (globset). binary() matches the binary name, which for unit tests is the crate name"
how_verified = "Context7 /nextest-rs/nextest, Name matchers and Basic predicates sections; tests narrows_test_with_no_prefix_as_contains_per_the_nextest_filterset_reference and the binary and package glob tests cite it"
fetched_at = 2026-12-07
version = "cargo-nextest 0.9.133"

[[sources]]
url = "https://github.com/nextest-rs/nextest/blob/main/site/src/docs/filtersets/reference.md"
query = ""
claim = "nextest operator precedence, tightest first: (), not/!, and/&/-, or/|/+; left to right within a group"
how_verified = "Context7 /nextest-rs/nextest, Operator precedence section with its worked examples"
fetched_at = 2026-12-07
version = "cargo-nextest 0.9.133"

[[sources]]
url = "https://github.com/nextest-rs/nextest/blob/main/site/src/docs/filtersets/index.md"
query = ""
claim = "several -E filtersets run their union; with substring filters after --, the union of filtersets is intersected with the union of the substring filters; --exact makes the names after -- match whole"
how_verified = "Context7 /nextest-rs/nextest, About filtersets and Selecting tests (--skip and --exact) sections"
fetched_at = 2026-12-07
version = "cargo-nextest 0.9.133"
```

## What changed

- `tomlctl/src/gate/runner/mod.rs`: the types (`Command`, `Scope`, `Selection`, `Recognised`, `ReportSpec`/`ReportFormat`, `TestId`, `LogFacts`, `Pattern`/`Field`/`Matcher`), the private `Adapter` trait and the `ADAPTERS` registry (cargo, js, python, dotnet, in the order the shell joined summary pieces), and the entry points `recognise`, `narrows`, `parse_log`, `default_rerun`, `without_passes` and `with_run_all` (inserts `run_all` before any ` -- ` or at the end of the command's words, ahead of a `2>&1` or pipe). A small shell lexer splits the `cd <dir> &&` prefix and leading assignments and marks a command plain only when no operator other than `2>&1` and no expansion follows. With no runner, `parse_log` reads every family plus the Playwright and Go lines (`Generic`), and also collects the repo-relative `path:line` paths a log names. Lines are split with trailing CRs stripped and ids sorted bytewise, matching `LC_ALL=C sort -u` over an MSYS-read log.
- `cargo.rs`: nextest and libtest recognition (`--manifest-path`, `-p`, scope flags such as `--profile` and `--features`, run-control flags ignored, target flags and filters as the selection); `stops_early` unless `--no-fail-fast`, a named profile included; `run_all = --no-fail-fast` unless `--fail-fast` or `--max-fail` is given; `parallel_safe` false. Log reading is a line-for-line port of the heredoc's nextest and libtest lines plus passed ids and binary ids. `narrows` translates nextest `-E` filtersets (`test()` with `=`, `~`, `/re/` and the contains default; `binary()` and `package()` with every matcher and the glob default; `&`, `|`, parentheses), names after `--` with `--exact`, and `-p`. Anything else gives none, including libtest filters, `test(#glob)`, `not`, `-`, `+`, keyword operators, positional filters before `--`, `--skip` and target flags. `default_rerun` keeps the scope and run-control words and appends ` -- --exact {ids}`.
- `cheap.rs`: the listed format, lint and type-check tools by their words, behind the usual launchers (npx, bunx, pnpm exec, bun x, uv run, python -m and so on), as tier cheap with no runner; `cargo clippy` and `cargo check` are not parallel-safe.
- `rerun.rs`: `fill_rerun` and `escape_regex`, moved from `plan/gate/list.rs` with their tests.
- `js.rs`, `python.rs`, `dotnet.rs`: registered stub adapters that own no runner, recognise nothing and say no to every pass line. `report.rs` is a stub holding only its module comment.
- `gate/mod.rs`: `pub(crate) mod runner;`.
- `plan/gate/list.rs`: uses `crate::gate::runner::fill_rerun`; `REGEX_META`, `fill_rerun`, `escape_regex` and their tests removed.
- `plan/gate/record.rs`: `without_passes` removed; `keep_tail` takes the runner `recognise` gives for the command and calls `runner::without_passes`.
- Fixtures: `tests/fixtures/gate_runner/cargo/nextest.log` and `libtest.log`. Their expected summary, failed ids and flaky counts in the tests are what the extract.sh heredoc printed for the same files (run under `LC_ALL=C`), and the same goes for the inline Playwright and Go log in `mod.rs`.

For the later tasks: the js, python and dotnet adapters fill their trait methods (`runners`, `recognise`, `summary`, `failed_ids`, `passed_ids`, `is_flaky_marker`, `is_pass_line`, `report`, `narrows`, `default_rerun`) without touching `mod.rs`. The no-runner path still counts the shell's `N rerun` flaky marker, which looks like pytest's and which the python adapter may take over. The gate record reads passed ids from a file of bare names, so judging a `binary()` or `package()` proof there needs the binary ids `LogFacts.binaries` holds, written beside them.
