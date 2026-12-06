Verdict: All five runners can list ids with outcomes and rerun a set of failed ids, but they differ on every axis: the id format, how the report is switched on, whether a filter that matches nothing fails, and whether a list-only command exists. So the adapter table needs about ten fields per runner, kept in tomlctl the way `.claude/generated.toml` is loaded (tomlctl/src/generated.rs:14). It also has to correct verification.md:43, because VSTest does have a narrow rerun form.

```toml sources
read_at = "923b8f4ae4f2becf50f0bdd93e4df83dbd17ed36"
dirty = []

[[source]]
path = ".implement-v2-runs/postmortem-2026-12/01-gates.md"
line = 309
claim = "Option B asks for a runner-adapter table: recognise, list-ids flag or JUnit path, id parsing, no-fail-fast flag, rerun template, list-only command; defaults shipped, overrides in .claude/gates.toml"

[[source]]
path = ".implement-v2-runs/postmortem-2026-12/01-gates.md"
line = 282
claim = "vitest 5.1.2: the non-TTY default reporter lists no test names; `vitest list -t` prints [] and exits 0 on no match; -t matching nothing exits 0 (lines 359-360)"

[[source]]
path = "claude/agents/verification.md"
line = 43
claim = "current per-runner rerun prose; states VSTest has no narrow form"

[[source]]
path = "claude/agents/verification.md"
line = 56
claim = "extract.sh parses human logs per runner (summary lines 56-65, failed ids 68-75); this is the knowledge the table would replace"

[[source]]
path = "tomlctl/src/generated.rs"
line = 14
claim = "precedent for a project contract file: CONFIG const, load() returns empty with no file, Err names the entry and key"

[[source]]
path = "tomlctl/src/plan/milestone.rs"
line = 156
claim = "gate_reruns_for: per-gate rerun templates already stored on milestones; the adapter default would fill these"

[[source]]
url = "https://learn.microsoft.com/en-us/dotnet/core/tools/dotnet-test-vstest"
claim = "VSTest: exit 0/1 only; zero matches warn and exit 0 unless RunConfiguration.TreatNoTestsAsError; --filter FullyQualifiedName=/~ with | and &; -t|--list-tests; --logger trx (page dated 2026-11-10, fetched 2026-12-06)"

[[source]]
url = "https://learn.microsoft.com/en-us/dotnet/core/tools/dotnet-test-mtp"
claim = "MTP mode chosen by global.json test.runner; --list-tests [text|json] (json from .NET 11); args after -- reach the app; exit 8 zero tests, 9 minimum violated; .NET 11 normalises a single empty module (page dated 2026-11-19, fetched 2026-12-06)"

[[source]]
url = "https://xunit.net/docs/getting-started/v3/microsoft-testing-platform"
claim = "xUnit v3 MTP options: --filter-method (several values per switch), --report-junit, --report-xunit-trx, --stop-on-fail; report filenames are file names only, written under TestResults (Context7 /websites/xunit_net)"

[[source]]
url = "https://xunit.net/docs/query-filter-language"
claim = "a filter that removes every test fails the assembly with MTP exit 8; --ignore-exit-code 8 suppresses it"

[[source]]
url = "https://github.com/nextest-rs/nextest/blob/main/site/src/docs/machine-readable/junit.md"
claim = "nextest JUnit is a profile key, [profile.<p>.junit] path, written to target/nextest/<p>/junit.xml (Context7 /nextest-rs/nextest)"

[[source]]
url = "https://github.com/nextest-rs/nextest/blob/main/site/src/docs/features/record-replay-rerun/rerun.md"
claim = "regular run with no tests exits 4 (NO_TESTS_RUN); cargo nextest run -R latest reruns failures but needs experimental.record"

[[source]]
url = "https://github.com/vitest-dev/vitest/blob/main/packages/vitest/src/node/reporters/json.ts"
claim = "vitest JSON: testResults[].name is the file, assertionResults[].fullName is ancestors plus title joined by spaces, status per test; without outputFile it writes a report file rather than stdout (Context7 /vitest-dev/vitest)"
```

## Answer

| runner | ids with outcomes | run everything | narrow rerun | list only | filter matches nothing |
|---|---|---|---|---|---|
| nextest 0.9.133 | JUnit via `[profile.X.junit] path` (`target/nextest/X/junit.xml`); the human log also prints `PASS`/`FAIL [..] <binary> <test>` lines; `--message-format libtest-json` is experimental | `--no-fail-fast` | `-E 'test(=a) \| test(=b)'` or `-- --exact a b` | `cargo nextest list -T json\|oneline` (builds) | exit 4 by default (`--no-tests=fail\|warn\|pass`) |
| vitest 5.x | `--reporter=json --outputFile=<p>` (file + `fullName` + `status`) or `--reporter=junit` | default (`bail` 0) | `vitest run <files> -t '<regex>'` | `vitest list <files> -t <p> --json` | `-t` miss exits 0 with every test skipped; no files found exits 1 unless `--passWithNoTests` |
| bun test 1.4.5 | `--reporter=junit --reporter-outfile=<p>` (nested `testsuite` per file and describe); the non-TTY log prints only `(fail)` lines | default (no `--bail`) | `bun test <files> -t '<regex>'` | none | exit 1, "matched 0 tests" (`--pass-with-no-tests` gives 0) |
| pytest 9.2.0 | `-rA` prints `PASSED\|FAILED <nodeid>`; `--junitxml=<p>` gives a dotted classname, not the node id | default (no `-x`/`--maxfail`) | node ids as args (or `--lf`) | `--collect-only -q` | `-k` miss exits 5; unknown node id exits 4 |
| dotnet VSTest | `--logger "trx;LogFileName=<f>"` | default | `--filter "FullyQualifiedName=A\|FullyQualifiedName=B"` | `-t`/`--list-tests` | exit 0 with a warning, unless `-- RunConfiguration.TreatNoTestsAsError=true` |
| dotnet MTP + xUnit v3 | `-- --report-junit` or `--report-xunit-trx` (file name only, under `TestResults`) | default (`--stop-on-fail off`) | `-- --filter-method A B` | `--list-tests` (`json` from .NET 11) | exit 8 (failed tests exit 2), `--ignore-exit-code 8` |

The table needs these fields: `detect` (a command regex, and for dotnet the `test.runner` key in `global.json`), `report_args` and `report_path` with `{report}`, `report_format` (junit, vitest-json, pytest-ra, trx), `id_from` (how an id is built from the report), `fail_fast_flags` (flags that `plan check` warns on), `rerun` (reusing verification.md's `{ids}`, `{ids_regex}` and `{ids_each:}` forms, plus a new `{ids_filter}` for VSTest), `list` (optional), `no_match_exit` with `strict_empty_args`, and `parallel_safe`. A project overrides any field by runner id in `.claude/gates.toml`, loaded the way `generated.rs` is.

## Findings

- **Library/API or file**: cargo-nextest 0.9.133 (installed, `cargo nextest --version`)
- **Source**: `cargo nextest run --help` (`--no-tests`, `--message-format`, `--no-fail-fast`); `cargo nextest list --help` (`-T`); Context7 /nextest-rs/nextest junit.md and rerun.md
- **Evidence-grade**: high
- **Finding**: Only nextest already fails on a filter that matches nothing (exit 4). Its stable id source is a JUnit profile key, not a flag, so the adapter's `report_args` must allow a profile name (`--profile ci`) plus a fixed path, not only a CLI flag.
- **Details**: `--no-tests` defaults to `auto` ("defaulting to fail"), and `fail` exits 4. A test failure exits 100 (verification.md:30 example). `--message-format libtest-json[-plus]` is marked experimental in `--help`, and `-R latest` reruns need `experimental.record`, so the adapter's rerun stays `-- --exact {ids}` or `-E 'test(=..)'`. JUnit `classname` is the binary id and `name` the test path (from the testcase layout, not re-observed here).
- **Counter**: The postmortem's logs from the private project show nextest 0.9.133 with a `[profile.ci] junit` key already in use. A project with no such profile would need the adapter to inject `--config` or fall back to the human log's `PASS`/`FAIL` lines.
- **Impact on plan / report**: The nextest default reads ids from JUnit when a profile defines one, and from the human `PASS/FAIL` lines otherwise. `no_match_exit = 4`.

- **Library/API or file**: vitest 5.1.2 (the private project, per the postmortem); docs from vitest main
- **Source**: .implement-v2-runs/postmortem-2026-12/01-gates.md:282-286 and :359-360; Context7 /vitest-dev/vitest json.ts, cli-api.ts, cli-generated.md (`--bail`, default 0)
- **Evidence-grade**: medium (the runs are the postmortem's, and the docs are main-branch rather than pinned 5.1.2)
- **Finding**: vitest is the one runner where a `-t` miss passes (exit 0, every test skipped). The `existence` proof therefore has to come from the report's ids and can never rest on the exit status.
- **Details**: The JSON reporter writes `testResults[].name` (the absolute file) and `assertionResults[].{fullName,status}`. `fullName` is the ancestor titles and the title joined by single spaces. Without `outputFile` it writes a report file instead of stdout, so the adapter must always pass `--outputFile`. `vitest list --json` returns `[]` on no match.
- **Counter**: A vitest 5.1.2 run of `vitest run -t nomatch` that exits non-zero would refute this. The planner's session `ee14d333` observed exit 0, and I did not rerun it.
- **Impact on plan / report**: `no_match_exit = 0` with `strict_empty_args` empty. An `expect_tests` check is mandatory for vitest rather than optional.

- **Library/API or file**: bun 1.4.5 (installed)
- **Source**: a scratch probe (`bun test -t nomatch` printed `error: regex "nomatch" matched 0 tests` and `EXIT=1`; `--reporter=junit --reporter-outfile=j.xml` wrote nested `<testsuite name="a.test.ts"><testsuite name="grp"><testcase name="two" classname="grp">`); `bun test --help`
- **Evidence-grade**: high
- **Finding**: bun has no list-only mode, and its non-TTY log names only failures, so the adapter's id source must be JUnit, and `list` stays empty for bun.
- **Details**: `--help` offers `--reporter=junit|dots`, `--reporter-outfile`, `-t/--test-name-pattern`, `--bail` and `--pass-with-no-tests`, and has no list or dry-run flag. An id is the file plus the describe chain plus the test name, which `{ids_regex}` (verification.md:84, ` > ` turned into a space) already matches.
- **Counter**: A bun release that adds a list command, or prints `(pass)` lines when stdout is a pipe, would change the default. Recheck at the pinned version a project uses.
- **Impact on plan / report**: `list = ""` and `no_match_exit = 1`. The existence check for bun reads the JUnit file.

- **Library/API or file**: pytest 9.2.0 (installed)
- **Source**: a scratch probe. `-k nomatch` gave `3 deselected` and `EXIT=5`. An unknown node id gave `ERROR: not found` and `EXIT=4`. `--collect-only -q` printed node ids and exited 0. `-rA` printed `PASSED test_a.py::TestG::test_p[1]` and `FAILED test_a.py::TestG::test_p[2]`. `--junitxml` gave `classname="test_a.TestG" name="test_p[1]"`.
- **Evidence-grade**: high
- **Finding**: pytest's JUnit ids are not rerunnable node ids, so the adapter's id source should be `-rA` short-summary lines (built in, and ids rerun verbatim) rather than JUnit.
- **Details**: Node ids passed as arguments rerun exactly the failures, which the `{ids}` form already handles. `extract.sh`'s `FAILED` sed (verification.md:71) already reads the `FAILED <nodeid>` lines. Mapping the dotted JUnit classname back to a file path is ambiguous across rootdirs and packages.
- **Counter**: A project that uses the `pytest-reportlog` plugin could take ids from JSON lines instead. That plugin is not built in, so it belongs in a project override, not the default.
- **Impact on plan / report**: `report_format = "pytest-ra"`, `report_args = "-rA"`, `no_match_exit = 5`, `list = "--collect-only -q"`.

- **Library/API or file**: claude/agents/verification.md:43, `dotnet test` under VSTest
- **Source**: learn.microsoft.com dotnet-test-vstest (dated 2026-11-10, fetched 2026-12-06), sections "Filter option details" and "Exit codes"
- **Evidence-grade**: high for the documented facts, medium for the theory-name caveat
- **Finding**: verification.md:43 says a VSTest `dotnet test` "has no narrow form". It does: `--filter "FullyQualifiedName=A|FullyQualifiedName=B"`. The adapter should carry it under a new `{ids_filter:FullyQualifiedName}` placeholder, and the prose at :43 should change with it.
- **Details**: The filter supports `=`, `~`, `|`, `&` and parentheses, and values are case-insensitive. VSTest exits only 0 or 1, and "when discovery finds no matching tests, the run prints a warning ... and still returns 0" unless `RunConfiguration.TreatNoTestsAsError=true`, which can be passed inline after `--`. The id the extractor takes from `Failed X [..]` (verification.md:75) is a display name: for an xUnit theory it carries `(x: 1)` arguments, which `FullyQualifiedName` lacks, so the template has to strip a trailing argument list and escape filter metacharacters.
- **Counter**: If xUnit's VSTest adapter reports display names that differ from `FullyQualifiedName` in more than the argument list, for example under a custom `methodDisplay`, `=` would miss them, and `~` would over-match.
- **Impact on plan / report**: Adds `{ids_filter:<prop>}` to the placeholder set, and `strict_empty_args = "-- RunConfiguration.TreatNoTestsAsError=true"` for VSTest. Touches claude/agents/verification.md (the :43 prose and the Step 3.4.2 placeholder list).

- **Library/API or file**: `dotnet test` with Microsoft.Testing.Platform and xUnit v3 (installed SDK 10.0.114)
- **Source**: learn.microsoft.com dotnet-test-mtp (dated 2026-11-19, fetched 2026-12-06); Context7 /websites/xunit_net (MTP options table, query-filter-language note) and /microsoft/testfx (exit codes 2, 8, 9, 13)
- **Evidence-grade**: high (docs). Not probed: no xunit.v3 package in the local NuGet cache.
- **Finding**: Under MTP an empty filter exits 8, failures exit 2, and reports are app-side options passed after `--`, with a file name only (`--report-junit --report-junit-filename f.junit.xml`) under `--results-directory`. The adapter therefore needs `report_path` built from the results directory, not from the argument.
- **Details**: The runner is chosen by `global.json` `{"test":{"runner":"Microsoft.Testing.Platform"}}` (or `DOTNET_TEST_RUNNER` from .NET 11), so detection must read that file, not the command text. `--list-tests` takes `json` only from .NET 11, so on SDK 10 it is text only. `--filter-method` accepts several values per switch, which makes the `{ids_each:--filter-method}` repeated form at verification.md:43 likely but not observed to work. From .NET 11, one empty module among several is normalised to success.
- **Counter**: A probe of `dotnet test -- --filter-method A --filter-method B` that errors on the repeated switch would mean changing the template to one switch with many values.
- **Impact on plan / report**: `detect` gets a `global_json_runner` condition. `no_match_exit = 8`, and `fail_exit` is a set (`2`, plus `13` for max-failed), not a single code.

- **Library/API or file**: tomlctl/src/generated.rs:14 (`CONFIG`, `load`) and tomlctl/src/plan/milestone.rs:156 (`gate_reruns_for`)
- **Source**: file reads at HEAD 923b8f4a
- **Evidence-grade**: high
- **Finding**: The override file should follow the `generated.rs` shape: a `CONFIG` const for `.claude/gates.toml`, a `KEYS` allow-list, and `load()` that returns the built-in defaults when the file is absent and an `Err` naming the runner id and key when a table is malformed. The adapter's `rerun` then supplies the default that `--gate-rerun` (milestone.rs:156) fills by hand today. This is `needs-plan`: a new module, a schema, the `plan check` fail-fast warning and the verification.md placeholder change must land together.
- **Details**: The fields are listed in the Answer. Matching stays a regex over ids, so tomlctl never evaluates nextest, VSTest or `-t` filter languages. `parallel_safe` (vitest, bun, pytest, single-project dotnet) feeds Option F1 of the postmortem.
- **Counter**: If the planner settles on Option A alone (batch executor, no `expect_tests`), only `rerun` and `fail_fast_flags` are needed, and the report and id fields are unused.
- **Impact on plan / report**: It sets the table's schema. Files touched: a new tomlctl/src/gates.rs (or similar), tomlctl/src/plan/milestone.rs, claude/agents/verification.md, and claude/skills/tomlctl/references/plan.md.

Coverage: I read 01-gates.md section 3, plus sections 4.1, 4.4 and 4.5 (lines 255-516), and claude/agents/verification.md in full. I read the head of tomlctl/src/generated.rs and grepped `gate_reruns` in plan/milestone.rs. Checks run: `--help` for nextest run and list, bun test probes (no-match exit, JUnit), pytest probes (`-k` miss, unknown node id, `--collect-only`, `-rA`, `--junitxml`) in the scratch directory, and git status on the cited paths. Candidates ruled out: nextest `-R latest` as the rerun default (experimental), and vitest JUnit as the id source (JSON gives file plus fullName more directly). Not probed: a vitest run and dotnet with xUnit v3 (no package cached, and restore needs the network). Out of lens, one line: per-file format and lint checks run early (postmortem 4.5) speak to the user's "lints and formatting caught earlier" and belong to a sibling lens.
Searched: Context7 /nextest-rs/nextest (JUnit, rerun), /vitest-dev/vitest (list, JSON reporter, bail), /microsoft/testfx (exit codes), /websites/xunit_net (MTP options, query filter); learn.microsoft.com dotnet-test, dotnet-test-mtp and dotnet-test-vstest, fetched 2026-12-06; web search "No test matches the given testcase filter exit code" (an issue trace, superseded by the VSTest page's Exit codes section). The newest source seen is dated 2026-11-19 (dotnet-test-mtp). Dead ends: Context7 has no `dotnet test` CLI entry.
