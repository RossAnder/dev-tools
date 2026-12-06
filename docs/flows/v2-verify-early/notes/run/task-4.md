Status: done — pytest adapter in place; the tree's compile now waits on one ReportFormat::Console arm in report.rs, a sibling's file

```toml run-note
files_touched = [
  "tomlctl/src/gate/runner/python.rs",
  "tomlctl/src/gate/runner/mod.rs",
  "tomlctl/tests/fixtures/gate_runner/python/pytest.log",
  "tomlctl/tests/fixtures/gate_runner/python/rerun.log",
]

[[deviations]]
what = "-k (and -m, --deselect, --ignore, --lf, --sw, --co) is recognised as a selection but narrows translates it to no pattern; only node-id and path arguments translate"
why = "pytest documents that -k matches marker names, function attributes and extra keywords as well as node-id parts, so any pattern over node ids under-selects; a proof would then pass while a marker-selected test failed. Probed: `pytest -k slow` ran test_marked, whose node id lacks 'slow'. The constraint 'a form with no documented meaning translates to none' and D23's no-guess rule settle it. Alternatives weighed: a case-insensitive substring regex over node ids (unsound, false passes), or a match-everything superset (sound but blames every suite failure on the check)"
means = "detail: selection by node id and -k"

[[deviations]]
what = "run_all is --maxfail=0 even when the command carries -x or --maxfail N; only --sw/--stepwise leaves it none"
why = "pytest's -x stores maxfail=1 in the same option as --maxfail and the last one given wins, so a trailing --maxfail=0 does not conflict, unlike cargo's --fail-fast with --no-fail-fast. Probed on pytest 9.2.0: `-x --maxfail=0` reported both failures; `--maxfail=0 -x` stopped after 1"
means = "design/verify.md runner module: run_all none where the command's own stop argument would conflict"

[[deviations]]
what = "the failed-id regex ports the whole `FAIL(ED)?` sed line of extract.sh, which also reads vitest and jest FAIL lines"
why = "that one sed serves pytest and the JS runners together; porting it whole keeps a pytest-only read and a no-runner read equal to the shell whatever the JS adapter ports, and duplicate ids dedupe in parse_log"
means = ""

[[deviations]]
what = "a launcher (python -m, uv run, uv run python -m) is recorded in scope.other, and an option of unknown arity followed by a bare word makes narrows and default_rerun answer none"
why = "the launch form changes sys.path and the environment, so a check under another launcher is not the gate's run; and with an unknown option's arity unknown, a path argument cannot be told from its value"
means = ""

[[tangential]]
kind = "bug"
area = "claude/agents/verification.md"
summary = "the shell extractor, and so parse_log, never reads pytest's `ERROR <node id>` short-summary lines, so a test that errors in setup is in neither the failed nor the passed ids"
why = "a proof (at least one passed id matches, no failed id does) can then pass while a test the check selects errored"

[[tangential]]
kind = "bug"
area = "tomlctl/src/gate/runner/report.rs"
summary = "parse_report matches ReportFormat exhaustively and has no arm for the new Console variant, so the crate does not compile until one is added (a console format has no report file; refusing it is enough)"
why = "the whole tomlctl build fails on it, and report.rs is held by another task in this launch"

[[tangential]]
kind = "debt"
area = "tomlctl/src/gate/runner/python.rs"
summary = "node ids are relative to pytest's rootdir while path and node-id arguments are resolved from the directory the command runs in; when the two differ, narrows' patterns and the default rerun's ids do not line up"
why = "the narrowed proof then fails with 'no passed test matches' and the rerun names ids pytest cannot find, costing a round"

[[checks]]
command = "rustfmt --edition 2024 --check tomlctl/src/gate/runner/python.rs"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check < tomlctl/src/gate/runner/mod.rs"
result = "pass"

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml --all-targets"
result = "fail"

[[checks]]
command = "cargo test --lib -- gate::runner:: (isolated copy of the crate with a Console arm in report.rs)"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-tests=fail -E 'test(/gate::runner::python::/)'"
result = "not-run"

[[sources]]
url = "https://docs.pytest.org/en/stable/reference/reference.html"
query = ""
claim = "-k names match case-insensitively as substrings of a test's keywords: its own name with parametrization id, its class, module and directory names, the names of markers applied to it or its parents, attributes set on the test function, and its extra_keyword_matches"
how_verified = "Context7 /websites/pytest_en_stable; probed on pytest 9.2.0: -k slow selected a test marked slow whose node id lacks the word"
fetched_at = 2026-12-07
version = "9.2.0"

[[sources]]
url = "https://docs.pytest.org/en/stable/reference/reference.html"
query = ""
claim = "-r CHARS: p passed, P passed with output, a all except p/P, A all, N resets; default fE; the last -r given replaces earlier ones"
how_verified = "Context7 /websites/pytest_en_stable for the chars; probed on pytest 9.2.0: `-rA -rfE` printed no PASSED lines, `-rfE -rA` did, and `-vrA` works as a cluster"
fetched_at = 2026-12-07
version = "9.2.0"

[[sources]]
url = "https://docs.pytest.org/en/stable/how-to/failures.html"
query = ""
claim = "-x stops after the first failure and --maxfail=N after N; the two share one setting and the last given wins, so a trailing --maxfail=0 makes the run continue past failures"
how_verified = "Context7 /websites/pytest_en_stable for the flags; probed on pytest 9.2.0 for the last-wins order"
fetched_at = 2026-12-07
version = "9.2.0"
```

## What changed

- `tomlctl/src/gate/runner/python.rs`: the pytest adapter (runner `pytest`, tier suite, parallel safe).
  - **Recognition.** It recognises `pytest` (any directory, `.exe`), `python`/`python3`/`python3.N -m pytest`, `uv run pytest` and `uv run python -m pytest`. It parses options the way argparse does, including short clusters such as `-vrA`.
  - **Scope and selection.** Path arguments become `scope.paths`. Node-id arguments and the selecting options become the selection.
  - **Stopping early.** `stops_early` is set by `-x`, `--exitfirst`, `--maxfail N` (the last given wins) and stepwise. `run_all` is `--maxfail=0` except under stepwise.
  - **Report.** The report is `-rA` with format console, unless the last `-r` already lists passes.
  - **Log reading.**
    - The summary is the last `=+ ... N passed|failed|error` line.
    - Failed ids come from the shell's `FAIL(ED)?` sed.
    - Passed ids come from `PASSED <node id>`.
    - The flaky marker is `N rerun`.
  - **Pass lines.** `is_pass_line` drops the `PASSED <id>` lines, the verbose `<id> PASSED [ n%]` lines and the xdist `[gwN] [ n%] PASSED <id>` lines.
  - **narrows.** It translates node ids to `^<id>(?:$|::|\[)` and paths to `^<path>(?:/|::)`. Both must lie inside the gate's paths, and the scope, including the launcher, must match. Every selecting option gives none.
  - **default_rerun.** It keeps the head and the options, drops paths and selection, and appends ` {ids}`.
  - **Tests.** There are 16 tests, under `gate::runner::python::tests`.
- `tomlctl/src/gate/runner/mod.rs` (granted by request Q1): added `ReportFormat::Console` (`"console"`).
- Fixtures under `tomlctl/tests/fixtures/gate_runner/python/`:
  - `pytest.log` is a real pytest 9.2.0 `-rA` run, with the rootdir rewritten to `/work` and the plugins line dropped.
  - `rerun.log` is hand-written in the pytest-rerunfailures format, because the plugin is not installed here.
  - I ran today's `extract.sh`, cut from `claude/agents/verification.md`, over both fixtures. Its SUMMARY, FAILED_IDS, PASSED_ANY and FLAKY_MARKERS output equals the values the tests assert.

## Request

Q1 asked for path `tomlctl/src/gate/runner/mod.rs`, ruled **granted**. The ruling noted that `parse_report` in `tomlctl/src/gate/runner/report.rs` matches `ReportFormat` exhaustively, and this task does not hold that file.

## Checks

- **Compile check on the shared tree:** fails only with E0004 in `tomlctl/src/gate/runner/report.rs`, the missing `Console` arm. That file belongs to another task in this launch. Its holder needs to add an arm such as `ReportFormat::Console => Err((Location::File, "a console log is not a report file".into()))`.
- **Tests:** so the tests could still run, I copied the crate into the session scratchpad, added that one arm there only, and built against a separate target dir. All 72 `gate::runner::` lib tests pass in the copy, the 16 pytest ones included. Clippy on the copy reports nothing in the runner files.
- **Accept check:** the accept nextest command is not run on the shared tree, because the crate does not compile there until report.rs gets its arm.
