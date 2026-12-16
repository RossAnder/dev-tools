Verdict: Fix all six in the adapters and the wrapper id path, not in the proof judge (tomlctl/src/plan/gate/record.rs:701 stays as it is): nextest is fixed by taking each test's final status (cargo.rs:322), pytest ERROR by reading the short summary (python.rs:400), JUnit pytest ids need a new Python::report_ids, .NET in a wrapper needs inner .fqn files (record.rs:511), and the environment variable needs a read of the process environment (dotnet.rs:212). Pytest console ids already line up with the working directory, so B-4e3b545e's premise is false for the console log. Both B-978be116 and B-23a29303 can be settled from source without a live MTP run.

```toml sources
read_at = "1da5f601e6ce5efe1ae63213cc75671b1ef408d5"
dirty = []

[[source]]
path = "tomlctl/src/gate/runner/cargo.rs"
line = 322
claim = "the nextest failed-id regex counts TRY n FAIL and FLAKY lines as failed; passed reads only plain PASS"

[[source]]
path = "tomlctl/src/gate/runner/cargo.rs"
line = 363
claim = "the flaky marker matches only a line starting FLAKY"

[[source]]
path = "tomlctl/tests/fixtures/gate_runner/cargo/nextest.log"
claim = "the fixture prints an invented 'TRY 2 FLAKY 2/2' line in place of nextest's 'TRY 2 PASS', and has no final FLAKY line"

[[source]]
path = "tomlctl/tests/fixtures/gate_runner/extract/cargo-nextest.out"
claim = "gate extract parity pins FAILED_COUNT 3 with the flaky case among the failed ids"

[[source]]
url = "https://github.com/nextest-rs/nextest/blob/main/nextest-runner/src/reporter/displayer/snapshots/nextest_runner__reporter__displayer__imp__tests__status_line_all_variants.snap"
claim = "nextest prints a flaky pass as 'TRY 2 PASS' during the run and 'FLAKY 2/2' in the final section; a flaky test set to fail prints 'FLKY-FL'; other failures print FAIL + LEAK, XFAIL, TRY n FL+LK, TRY n LKFAIL and TRY n TMT"

[[source]]
url = "https://github.com/nextest-rs/nextest/blob/main/site/src/docs/features/retries.md"
claim = "flaky tests count as successes by default, so the run exits 0"

[[source]]
path = "tomlctl/src/gate/run_list.rs"
line = 528
claim = "an attempt that exits 0 with flaky markers is Outcome::Flaky, so only the proofs and the id files see the flaky test as failed"

[[source]]
path = "tomlctl/src/gate/runner/python.rs"
line = 400
claim = "pytest failed ids are read only from FAIL/FAILED lines; ERROR lines are never read"

[[source]]
path = "tomlctl/src/gate/runner/python.rs"
line = 427
claim = "the pytest report spec is Console, and Python implements no report_ids"

[[source]]
path = "tomlctl/src/gate/runner/mod.rs"
line = 84
claim = "Adapter::report_ids defaults to None, and it is passed the gate's base directory as root"

[[source]]
path = "tomlctl/src/gate/run_list.rs"
line = 1547
claim = "inner_ids maps each wrapper runner's report through read_report_ids; a runner whose adapter maps nothing gives no ids"

[[source]]
path = "tomlctl/src/plan/gate/run_dir.rs"
line = 266
claim = "a wrapper runner with no declared format gets report_format(runner), which is None for pytest"

[[source]]
path = "tomlctl/src/gates_config.rs"
line = 509
claim = "a wrapper runner may declare format = junit"

[[source]]
path = "tomlctl/src/gate/runner/report.rs"
line = 474
claim = "a JUnit case carries file (from the case or its suite), classname and name; an error child makes it failed"

[[source]]
path = "tomlctl/src/plan/gate/record.rs"
line = 511
claim = "runner_ids sets qualified to Some(None) for a .NET runner, so judge returns not_run: 'left no fully qualified test names'"

[[source]]
path = "tomlctl/src/gate/run_list.rs"
line = 1649
claim = "write_inner_ids writes only the .failed and .passed id files per runner; no .fqn or .assemblies files"

[[source]]
path = "tomlctl/src/gate/run_list.rs"
line = 1497
claim = "write_qualified writes .fqn and .assemblies for a single-runner gate only, and only when the reports cover the log"

[[source]]
path = "tomlctl/src/gate/run_list.rs"
line = 314
claim = "a rerun merge copies the qualified files of the gate log, but only the id files of each inner runner"

[[source]]
path = "tomlctl/src/gate/runner/dotnet.rs"
line = 212
claim = "platform_of_variable reads DOTNET_TEST_RUNNER only from the command's own assignments"

[[source]]
path = "tomlctl/src/gate/runner/dotnet.rs"
line = 499
claim = "recognise falls back from the command's variable straight to global.json"

[[source]]
url = "https://raw.githubusercontent.com/dotnet/docs/main/docs/core/tools/dotnet-test.md"
claim = "(fetched 2026-12-16, ms.date 2026-11-10) DOTNET_TEST_RUNNER, from .NET 11, takes VSTest or Microsoft.Testing.Platform in any case, overrides global.json, and an empty or unknown value falls back to global.json"

[[source]]
path = "tomlctl/src/gate/runner/dotnet.rs"
line = 799
claim = "the MTP module-line regex requires a lowercase word after '<assembly>.dll (<tfm|arch>) '"

[[source]]
url = "https://github.com/dotnet/sdk/blob/release/10.0.1xx/src/Cli/dotnet/Commands/Test/MTP/Terminal/TerminalTestReporter.cs"
claim = "the 10.0.1xx and 2xx AppendAssemblySummary writes '<assembly> (<tfm|arch>) <passed|failed|failed with N error(s)|Zero tests ran> (<duration>)', once per module when ShowAssemblyStartAndComplete"

[[source]]
url = "https://github.com/dotnet/sdk/blob/main/src/Cli/dotnet/Commands/Test/MTP/MicrosoftTestingPlatformTestCommand.cs"
claim = "(main at 6cb3a05, 2026-11-27) ShowAssemblyStartAndComplete = !isJsonDiscovery; the contextual '[module tfm]' form applies only when TF_BUILD=true and parallelism > 1"

[[source]]
url = "https://github.com/xunit/xunit/blob/main/src/xunit.v3.runner.common/Results/Builtin/TrxResultWriterMesageHandler.cs"
claim = "(799c7a7, 2026-10-13) xUnit v3's TRX writer emits TestDefinitions/UnitTest with storage=AssemblyPath and a TestMethod with codeBase, className and name=MethodName"

[[source]]
url = "https://github.com/xunit/xunit/blob/main/src/common/MicrosoftTestingPlatform/CommandLineOptionsProvider.cs"
claim = "--report-xunit-<id> is built from the registered result writers, TrxResultWriter included; --filter-method takes one or more fully qualified method names ('Ns.Class.Method') with * only at the ends"

[[source]]
url = "https://github.com/xunit/xunit/blob/main/src/xunit.v3.runner.common/Filtering/XunitFilters.cs"
claim = "a method filter matches '{TestClassName}.{TestMethodName}', with no theory arguments"

[[source]]
path = "tomlctl/src/gate/runner/report.rs"
line = 537
claim = "the TRX reader takes storage from UnitTest and the qualified name from TestMethod className + name, which is xUnit v3's shape"

[[source]]
path = "tomlctl/src/gate/runner/rerun.rs"
line = 78
claim = "{ids_methods} strips a theory's argument list; the MTP default rerun uses it (dotnet.rs default_rerun)"

[[source]]
path = "claude/agents/verification.md"
line = 37
claim = "the verification agent's example and guidance (line 43) still give {ids_each:--filter-method}, which passes theory ids with their arguments"

[[source]]
path = "tomlctl/tests/fixtures/gate_runner/dotnet/mtp.trx"
claim = "the MTP fixture TRX has no TestDefinitions, so the fixture understates what xUnit v3 writes"
```

## Answer

1. **FLAKY (B-f473ca1c).** Real nextest prints `TRY 1 FAIL`, then `TRY 2 PASS`, then a final `FLAKY 2/2`. `Cargo::failed_ids` (cargo.rs:322) lists the test as failed from both the first and last of those lines, and `passed_ids` never reads `TRY n PASS`. The fix is to take each id's last status line: pass for `PASS`, `TRY n PASS`, `FLAKY`, `SLOW`, `LEAK` and `TIMEOUT-PASS`; fail for `FAIL`, `TRY n FAIL`, `FLKY-FL`, `TIMEOUT`, `ABORT`, `SIG*` and the leak/timeout-retry forms. Also count `TRY n PASS` as a flaky marker. Rewrite the fixture to match real output and refresh `extract/cargo-nextest.{ids,out}`. No change goes in `evaluate_proofs` or `judge`.
2. **pytest ERROR (B-32cd80f6).** Read `ERROR <id>` as a failed id, but only inside the short-summary section: a passed test's captured log prints `ERROR    root:test_l.py:3 boom` (checked on pytest 9.2.0). Collection errors give a file-path id (`ERROR pkg/tests/test_c.py`).
3. **pytest rootdir (B-4e3b545e).** On pytest 9.2.0, the `-rA` summary and `-v` lines print ids relative to the directory pytest was started in, through `Config.cwd_relative_nodeid`, even for `../other/...`. That is the same base node-id arguments resolve from. The console path needs no change, only a pinning test whose fixture has a `rootdir:` line differing from the run directory. The rootdir problem is real only for JUnit.
4. **JUnit pytest ids (B-be05ca26).** Add `Python::report_ids` for JUnit. Its `classname` is a dotted path relative to rootdir (`pkg.tests.test_k.TestG`), with the parametrised name in `name`; under `junit_family=xunit1` it also carries `file`. Map it to `<file relative to the gate dir>::<classes>::<name>` by finding the ancestor of `root` under which the module file exists. A wrapper must declare `format = "junit"`. Dotted directory names and `--junit-prefix` can't be undone this way.
5. **.NET inside a wrapper (B-a0974748).** `needs-plan`. `inner_ids` should also build a `Qualified` for each .NET inner runner. `write_inner_ids` should then write `.fqn` and `.assemblies` files beside `<id>.<runner>.log`, under `write_qualified`'s rules. `runner_ids` should read them instead of `then_some(None)` (record.rs:511), and the rerun merge (run_list.rs:314) should copy them.
6. **DOTNET_TEST_RUNNER from the environment (B-1ec37af9).** After the command's own assignment and before global.json, read `std::env::var("DOTNET_TEST_RUNNER")`, using the same case-insensitive matching and falling through on an empty or unknown value. Keep it injectable, as `platform_of(env, inherited)`, since `set_var` is unsafe in edition 2024 and the tests run in parallel.
7. **B-978be116** can be settled from source. xUnit v3's MTP TRX does write `TestDefinitions/UnitTest@storage` and `TestMethod@className/name`, which is exactly what report.rs:537 reads. The module regex matches the SDK's line in 10.0.1xx, 2xx and main, except `Zero tests ran` (capital Z) and main's Azure Pipelines-only contextual form. Optionally widen it, and add TestDefinitions to `mtp.trx`.
8. **B-23a29303** can be settled from source. xUnit's `--filter-method` matches `Type.Method` with no arguments, so `{ids_each:--filter-method}` with `Ns.Calc.Adds(a: 1)` selects nothing. tomlctl's default rerun already uses `{ids_methods}` (rerun.rs:78), so only verification.md:37 and :43 are wrong. Point them at `{ids_methods}`.

## Findings

- **Library/API or file**: tomlctl/src/gate/runner/cargo.rs:322 `Cargo::failed_ids` / :343 `passed_ids` / :363 `is_flaky_marker`
- **Source**: Context7 /nextest-rs/nextest, status_line_all_variants.snap and retries.md; tomlctl/tests/fixtures/gate_runner/cargo/nextest.log
- **Evidence-grade**: high
- **Finding**: A test that passed on retry is listed as failed (from `TRY 1 FAIL` and `FLAKY 2/2`) and is never listed as passed, so any proof over it fails. Classify each id by its last status line.
- **Details**: `NEXTEST_FAIL` matches `(TRY n )?(FAIL|FLAKY|…)`. Real flaky output during the run is `TRY 2 PASS`, which `NEXTEST_PASS` (`^ *PASS +\[`) misses. The fixture's `TRY 2 FLAKY 2/2` line does not exist in nextest, and it hides the bug. The same fix should add the forms the regex misses (`FLKY-FL`, `FAIL + LEAK`, `XFAIL`, `TRY n FL+LK`/`LKFAIL`/`TMT`) to the failed side. Files: cargo.rs, tests/fixtures/gate_runner/cargo/nextest.log, extract/cargo-nextest.ids, extract/cargo-nextest.out, and the cargo.rs tests that assert `flaky_markers == 0` and list `a_flaky_case` among the failed ids.
- **Counter**: A nextest version that prints a flaky pass's intermediate line as anything other than `TRY n PASS` would change the classifier's inputs. The snapshot is from nextest main, and the installed nextest version was not checked.
- **Impact on plan / report**: The fix belongs in the adapter, since one change corrects the id files, the proofs and the agent's `gate extract` ids together. `evaluate_proofs` stays unchanged.

- **Library/API or file**: tomlctl/src/gate/runner/python.rs:400 `Python::failed_ids`
- **Source**: a pytest 9.2.0 run in scratch: `ERROR tests/test_e.py::test_setup - RuntimeError: setup boom`, `ERROR tests/test_e.py::test_teardown - …` (a teardown error on a test that also printed `PASSED`), `ERROR pkg/tests/test_c.py` (collection), and a captured log line `ERROR    root:test_l.py:3 boom` in a passed test's section
- **Evidence-grade**: high
- **Finding**: Read the short summary's `ERROR <id>` lines as failed ids, only between the `short test summary info` banner and the final count line.
- **Details**: The current regex is `^ *FAIL(ED)? +…`. A plain `^ERROR +` would turn captured log records into ids. With the ERROR ids read, a failure with only errors also stops looking id-less to the transient retry (run_list.rs:620) and gets a narrow rerun. Add a fixture with failing setup and teardown fixtures and a captured error log. Files: python.rs and a new fixture under tests/fixtures/gate_runner/python/.
- **Counter**: A custom `log_format` printing `ERROR <word>` inside the summary section, which is unlikely since pytest writes only report lines there.
- **Impact on plan / report**: A small apply-sized task.

- **Library/API or file**: tomlctl/src/gate/runner/python.rs:390 `failed_ids`/`passed_ids` (console ids) vs B-4e3b545e
- **Source**: pytest 9.2.0 `_pytest/terminal.py` `_get_node_id_with_markup`, which calls `config.cwd_relative_nodeid`. A run from `pkg/` with rootdir `proj` printed `PASSED tests/test_e.py::test_ok`, and `../other/test_far.py::test_far` for a test outside the start directory.
- **Evidence-grade**: high for pytest 9.2.0; medium for older pytest
- **Finding**: Console ids are already relative to the start directory, so they line up with node-id arguments and with `narrows`. B-4e3b545e is a non-issue for the console log. Add a regression fixture whose `rootdir:` line differs from the run directory, and close the item.
- **Details**: `cwd_relative_nodeid` rewrites the rootdir-relative id against `invocation_params.dir`. The `-v` progress lines use the same base. Only the JUnit classname stays relative to rootdir.
- **Counter**: A pytest version whose short summary prints `rep.nodeid` directly. Only 9.2.0 was run here.
- **Impact on plan / report**: Turns a debt item into a test-only task.

- **Library/API or file**: tomlctl/src/gate/runner/python.rs:427 `report` (Console) and the missing `report_ids`; mod.rs:84; run_list.rs:1547 `inner_ids`
- **Source**: pytest 9.2.0 `--junitxml` output: xunit2 gives `classname="pkg.tests.test_k.TestG" name="test_p[a.b]"`, and xunit1 adds `file="pkg/tests/test_k.py" line="2"`. `_pytest/junitxml.mangle_test_address` turns `/` into `.` and drops `.py`.
- **Evidence-grade**: high on the JUnit shape; medium on the mapping design
- **Finding**: Implement `Python::report_ids` for JUnit, giving the console's id form relative to the start directory, so a pytest runner inside a wrapper with `format = "junit"` gets runner id files and its checks get proved.
- **Details**: Use `file` when it is present. Otherwise take the longest classname prefix whose `<ancestor of root>/<prefix as path>.py` exists; the remaining segments are classes, then `::<name>`. Make the module path relative to `root`, which `inner_ids` passes as the gate's base. A wrapper's mixed log may still carry a `rootdir:` line, but `-q` drops it, so it can't be relied on. Files: python.rs, plus a JUnit fixture under tests/fixtures/gate_runner/python/.
- **Counter**: A pytest JUnit writer that emits node ids directly (no released family does), or a project using `--junit-prefix` or dotted directory names, which this mapping cannot invert.
- **Impact on plan / report**: Its own task. Narrowing through a wrapper (mod.rs:714) already yields node-id patterns relative to the check's directory, so the mapped ids must use that base.

- **Library/API or file**: tomlctl/src/plan/gate/record.rs:511 `RunDir::runner_ids`; tomlctl/src/gate/run_list.rs:1547 `inner_ids`, :1649 `write_inner_ids`, :1497 `write_qualified`, :314 rerun merge copy
- **Source**: the file:line reads above
- **Evidence-grade**: high
- **Finding**: `needs-plan`. Make a .NET inner runner write and read fully qualified names, so a wrapper can prove .NET checks.
- **Details**: `runner_ids` gives `qualified: Some(None)` for vstest and mtp, which `judge` turns into not_run. The steps are ordered. First, `inner_ids` (or a sibling) builds a `Qualified` from each fresh TRX file of a vstest or mtp inner runner (`dotnet::read_qualified`, merging `by_id` and `storages`), held on `Attempt` beside `inner`. Second, `write_inner_ids` writes `.fqn` for passed, `.fqn` for failed only when every failed id has a name, and `.assemblies` beside `runner_log_path`. `reports_cover_log` runs over the wrapper log, which also holds the other runners' output. Third, `runner_ids` reads those files the way `ids` does (record.rs:439). Fourth, the merge at run_list.rs:314 copies them. Separately, a .NET check through a wrapper may fail to narrow at all: `whole_words` drops the project path, `dotnet::narrows` then needs `project_under_solution`, and `project_assemblies` returns None for a wrapper gate. This was not traced to an end.
- **Counter**: If `narrows_through` gives no pattern for a typical `dotnet test <proj> --filter-method X` check against a wrapper, the qualified files would prove nothing until narrowing is fixed too. The cargo.rs-style tests at record.rs:1960 would show it.
- **Impact on plan / report**: A milestone task that touches run_list.rs, record.rs and possibly mod.rs and dotnet.rs. Depends on nothing else here.

- **Library/API or file**: tomlctl/src/gate/runner/dotnet.rs:212 `platform_of_variable`, :499 `Dotnet::recognise`
- **Source**: dotnet/docs dotnet-test.md (raw main, fetched 2026-12-16)
- **Evidence-grade**: high
- **Finding**: When the command has no assignment, also read the variable from the process environment, before global.json.
- **Details**: The docs define the order as the variable first (VSTest or Microsoft.Testing.Platform, any case), then global.json, then VSTest, with an empty or unknown value falling through. The gate script inherits tomlctl's environment, and `start_dir` already reads process state (`current_dir`). Split out a pure `platform_of(env, inherited: Option<&str>)` and test that instead of calling `set_var`, which is unsafe in edition 2024. Note the variable exists only from .NET 11, and the command-assignment path already ignores that.
- **Counter**: The gate list being emitted in one process and run in another with a different environment. Both are launched from the orchestrator's session, so it is unlikely.
- **Impact on plan / report**: A small task touching dotnet.rs only.

- **Library/API or file**: tomlctl/src/gate/runner/dotnet.rs:799 `reports_cover_log` MTP_MODULE; tomlctl/src/gate/runner/report.rs:537 (B-978be116)
- **Source**: dotnet/sdk TerminalTestReporter.cs at release/10.0.1xx, release/10.0.2xx and main 6cb3a05 (2026-11-27); MicrosoftTestingPlatformTestCommand.cs at main; xunit TrxResultWriterMesageHandler.cs 799c7a7 (2026-10-13) and CommandLineOptionsProvider.cs
- **Evidence-grade**: high (source at a named branch, not a live run)
- **Finding**: Resolve B-978be116. xUnit v3's MTP TRX does carry TestDefinitions with storage, and the module line is `<assembly> (<tfm|arch>) <result> (<duration>)`, which the regex matches apart from `Zero tests ran`.
- **Details**: `RecordTestDefinition` adds a `UnitTest` with `storage=AssemblyPath` and a `TestMethod` with `className` and `name=MethodName`. It skips a test only when its assembly or test metadata is missing. `--report-xunit-trx` is built as `"report-xunit-" + id` over the registered writers, `trx` included. The SDK prints one summary line per module whenever `ShowAssemblyStartAndComplete` (`!isJsonDiscovery`) is set. The result word can be `Zero tests ran`, which the `[a-z]` misses, as is main's `[module tfm|arch]` form (TF_BUILD=true and parallelism > 1 only). A zero-test module also writes no `UnitTest`, so the two counts usually still agree. Optional edits: let the regex accept `Z`, and add `TestDefinitions` to tests/fixtures/gate_runner/dotnet/mtp.trx.
- **Counter**: A live MTP solution log on the user's SDK showing a module line in another shape, or a TRX with no TestDefinitions. That would be a regression against the source read here.
- **Impact on plan / report**: Closes the question with at most a one-character regex change and a fixture edit. No live run needed.

- **Library/API or file**: claude/agents/verification.md:37 and :43; tomlctl/src/gate/runner/rerun.rs:78 `methods` (B-23a29303)
- **Source**: xunit CommandLineOptionsProvider.cs (`filter-method`, `ArgumentArity.OneOrMore`, "fully qualified method names (i.e., 'MyNamespace.MyClass.MyTestMethod')"); XunitFilters.cs:240 matching `$"{TestClassName}.{TestMethodName}"`
- **Evidence-grade**: high
- **Finding**: Resolve B-23a29303. A theory id with arguments matches no method filter, so `{ids_each:--filter-method}` reruns zero tests. Point verification.md at `{ids_methods}`, which tomlctl's own MTP default rerun already uses and which strips the arguments.
- **Details**: `fill_rerun`'s `{ids_methods}` gives `--filter-method 'Ns.Calc.Adds'`, once per method. `tomlctl gate rerun --form`, which verification.md calls at line 154, fills it. Line 157's list of placeholders should name it too. A residual gap: a test with a custom `DisplayName` has a display id that is not `Type.Method(args)`, so `methods()` gets it wrong. Filling from `Qualified.by_id` would fix that, but it is a separate item.
- **Counter**: An xUnit version whose method filter also matches display names with arguments. XunitFilters.cs at main matches only `Type.Method`.
- **Impact on plan / report**: A doc edit to verification.md (lines 37, 43 and 157). This touches `claude/**/*.md`, so the change runs the dispatch-test gate.

Coverage: read in full tomlctl/src/gate/runner/python.rs (non-test part), dotnet.rs:1-830, mod.rs:40-520 and 700-830, rerun.rs, record.rs:380-800, run_list.rs:510-690, 795-990 and 1480-1690, gates_config.rs:80-120 and 470-530; the fixtures cargo/nextest.log, python/pytest.log and rerun.log, dotnet/mtp.log and mtp.trx, extract/cargo-nextest.*; backlog rows B-f473ca1c, B-32cd80f6, B-4e3b545e, B-be05ca26, B-a0974748, B-1ec37af9, B-978be116 and B-23a29303. Checks run: pytest 9.2.0 runs in scratch (ERROR forms, ids from a subdirectory and from outside it, `--rootdir`, JUnit xunit1 and xunit2, captured-log ERROR, `-q` hiding `rootdir:`). Ruled out: changing `judge` or `evaluate_proofs` for FLAKY (fixing the adapter covers the id files and the reruns too) and a console fix for rootdir (pytest already prints ids relative to the start directory). Noted for sibling lenses: Generic Playwright `N flaky` lists flaky tests as failed (mod.rs:395, used only when no runner is given), and an MTP retry log line `failed (try n)` followed by a pass may leave the id in both lists (dotnet.rs:669, not verified).
Searched: Context7 /nextest-rs/nextest (flaky output, status levels); Brave "DOTNET_TEST_RUNNER environment variable…"; fetched dotnet/docs dotnet-test.md raw (2026-12-16); gh api dotnet/sdk TerminalTestReporter.cs (main, release/10.0.1xx, release/10.0.2xx) and MicrosoftTestingPlatformTestCommand.cs (main 2026-11-27); gh search and api xunit/xunit TrxResultWriterMesageHandler.cs (2026-10-13), CommandLineOptionsProvider.cs and XunitFilters.cs. Newest source seen: 2026-11-27. No live dotnet run was possible here, because dotnet does not start on this machine.
