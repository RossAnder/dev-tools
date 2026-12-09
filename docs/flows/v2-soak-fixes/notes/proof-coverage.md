Verdict: Today no dotnet filter and no multi-runner wrapper gate can prove an accept check. `Dotnet::narrows` (tomlctl/src/gate/runner/dotnet.rs:535) always returns None, and a `[[gate]]` entry names only one `runner`. Prove dotnet checks from the TRX `TestMethod className`/`name`, not from the display name, and only when the report covers every project the gate ran. Leave a multi-runner wrapper unprovable and split it into one gate per runner. De-duplicate on the filled rerun text: `gate run-list` should run each distinct text once, and `narrow_list` should list it once with every full command it stands for.

```toml sources
read_at = "cad29023c8a9b96f822aac007d7d1fd84a8fbf44"
dirty = []

[[source]]
path = "tomlctl/src/plan/gate/list.rs"
line = 217
claim = "proof() tries each suite gate through runner::narrows and keeps the first pattern; a check with no pattern stays a command or a skip"

[[source]]
path = "tomlctl/src/plan/gate/list.rs"
line = 341
claim = "only commands that recognise() calls Tier::Suite are proof candidates, so an unconfigured `bun run gates` is never one"

[[source]]
path = "tomlctl/src/plan/gate/list.rs"
line = 585
claim = "narrow_list dedups on the full command (stands_for), not on the filled rerun text"

[[source]]
path = "tomlctl/src/plan/gate/list.rs"
line = 784
claim = "stands_for maps a narrowed command text to a single full command (BTreeMap<String,String>)"

[[source]]
path = "tomlctl/src/plan/gate/record.rs"
line = 565
claim = "evaluate_proofs recomputes narrows(check, gate), falls back to Pattern::parse of the stored text, and judges it over the gate's .log.passed/.log.ids and log facts"

[[source]]
path = "tomlctl/src/plan/gate/record.rs"
line = 631
claim = "judge: fail on any matching failed id, fail when no passed id matches, else pass"

[[source]]
path = "tomlctl/src/plan/gate/record.rs"
line = 441
claim = "proof ids come only from <id>.log.passed, <id>.log.ids and parse_log of <id>.log; there is no per-id field beyond LogFacts.binaries"

[[source]]
path = "tomlctl/src/gate/runner/mod.rs"
line = 587
claim = "narrows requires both commands to be plain, recognised Tier::Suite, and of the same runner; extra holds the check's words after the gate text only when the check starts with the gate"

[[source]]
path = "tomlctl/src/gate/runner/mod.rs"
line = 635
claim = "Pattern fields are Name, Binary, Package and File only; Display/parse use the nextest filterset spelling"

[[source]]
path = "tomlctl/src/gate/runner/mod.rs"
line = 555
claim = "a configured [[gate]] yields one Recognised with one runner taken from the entry"

[[source]]
path = "tomlctl/src/gate/runner/dotnet.rs"
line = 532
claim = "Dotnet::narrows always returns None, because the id is a display name whose form the framework decides"

[[source]]
path = "tomlctl/src/gate/runner/dotnet.rs"
line = 548
claim = "the dotnet default rerun rebuilds from parsed.kept, which drops selection words, so a gate and its filtered check get the same rerun text for the same ids"

[[source]]
path = "tomlctl/src/gate/runner/dotnet.rs"
line = 40
claim = "the VSTest report args pass a fixed LogFileName under --results-directory {report_dir}"

[[source]]
path = "tomlctl/src/gate/runner/dotnet.rs"
line = 337
claim = "parse_args collects --filter/--filter-class/--filter-method words into selection, --project/--solution values into paths, and sets doubtful for an unknown option arity"

[[source]]
path = "tomlctl/src/gate/runner/report.rs"
line = 426
claim = "the TRX reader keeps only UnitTestResult testName and outcome; classname is None for TRX"

[[source]]
path = "tomlctl/src/gate/runner/rerun.rs"
line = 78
claim = "{ids_methods} and {ids_filter:FullyQualifiedName} already assume a dotnet id is Namespace.Class.Method(args)"

[[source]]
path = "tomlctl/src/gate/runner/js.rs"
line = 465
claim = "a configured gate narrows only through the check's extra words after the gate text"

[[source]]
path = "tomlctl/src/gate/run_list.rs"
line = 778
claim = "report ids replace the log's passed and failed ids wholesale when a report parses"

[[source]]
path = "tomlctl/src/gate/run_list.rs"
line = 662
claim = "each entry fills and launches its own rerun; there is no cross-entry memo"

[[source]]
path = "tomlctl/src/gates_config.rs"
line = 21
claim = "a [[gate]] entry has a single optional `runner` key and no key naming the commands a wrapper runs"

[[source]]
url = "https://learn.microsoft.com/en-us/dotnet/core/testing/selective-unit-tests"
claim = "a bare --filter value means FullyQualifiedName~value; operators are = != ~ !~; lookups are case-insensitive; escape sequences and %2C for a comma (page updated 2026-11-06, fetched 2026-12-09)"

[[source]]
url = "https://xunit.net/docs/query-filter-language"
claim = "v3 simple filters match a fully qualified class name or method name, and a leading or trailing * is a wildcard (Context7 /websites/xunit_net, 2026-12-09)"

[[source]]
url = "https://xunit.net/docs/config-xunit-runner-json"
claim = "methodDisplay defaults to classAndMethod and can be set to method, so the display name is not reliably the FQN (Context7, 2026-12-09)"

[[source]]
url = "https://source.dot.net/Microsoft.VisualStudio.TestPlatform.Extensions.Trx.TestLogger/Utility/Converter.cs.html"
claim = "the VSTest TRX logger sets TestMethod className/name from the test case's FullyQualifiedName"

[[source]]
url = "https://github.com/microsoft/vstest/pull/15788"
claim = "with an explicit LogFileName, each test assembly's TrxLogger writes to the same fixed path, so the last project overwrites the rest; the fix PR was still open"
```

## Answer

Today the gate list proves nothing for dotnet or for a wrapper, so every such accept check runs as a separate whole command. That is fail-safe, but it is slow and it duplicates reruns.

1. **dotnet.** Prove from the fully qualified names (FQN) in the TRX report, never from the display name, which `methodDisplay` or `[Fact(DisplayName=…)]` can change.
   - The TRX reader has to join each `UnitTestResult/@testId` to `UnitTest/TestMethod/@className` and `@name`.
   - Each id's FQN has to be stored beside `.log.passed`, in the same way `LogFacts.binaries` sits beside the ids.
   - `Pattern` needs a qualified-name field. Each filter form maps onto it:
     - VSTest `FullyQualifiedName=` becomes a case-insensitive equality.
     - `FullyQualifiedName~` and a bare value become a case-insensitive contains, after unescaping `\x` and `%2C`.
     - MTP `--filter-class` matches the FQN's class part, and `--filter-method` the whole FQN without theory arguments. A leading or trailing `*` is a wildcard, and several values are OR'd.
     - Every other form (`!=`, `!~`, Name/Trait/Category, `--filter-query`, `--treenode-filter`, or a mix of class and method filters) yields None.
2. **Scope under a dotnet gate.** The check's platform, `cd`, `paths` and `other` must equal the gate's. Neither may be `doubtful`, and the gate must carry no selection.
   - A `--project P` check under a `--solution S` gate stays None until P is shown to belong to S. One way to show it is to match TRX `storage` against P's assembly.
   - A `--solution` gate, or any gate that runs several test projects, may prove only once its report holds every project. Today VSTest is given a fixed `LogFileName` that the last project overwrites. Give each entry its own results directory with no fixed name, and read every `*.trx` in it.
3. **Wrapper gates (`bun run gates`).** The id files and `LogFacts` carry no runner per id, and a gate entry has one `runner` and one report.
   - A multi-runner wrapper cannot attribute ids to a runner, so a pattern from one runner could match another runner's ids. It must stay unprovable. That is already true unless it is configured, because an unconfigured wrapper is not recognised as a suite.
   - The cheap fix is to declare one gate per inner runner. A single-runner wrapper keeps today's path, where the check is the gate text plus extra words (js.rs:465).
   - Proving through a multi-runner wrapper would need one `[[gate]]` key per inner command, one report per inner runner, and ids tagged with their runner (`needs-plan`).
4. **Rerun de-duplication.** dotnet and js reruns are rebuilt from the words left after selection is dropped. So a gate and a filtered check that fail the same ids produce byte-identical rerun text.
   - In `gate run-list`, memoise by the filled text within one run directory. The second entry reuses the first entry's rerun log and facts.
   - In `narrow_list`, group by the filled text: emit one entry and let `narrows` list every full command it stands for. `stands_for` then becomes text→[full commands], and `full_command`, `base_list` and the record's row mapping follow it (`needs-plan`).
   - Text equality is enough, because the filled rerun includes its `cd`, its env and every kept word.

## Findings

- **Library/API or file**: tomlctl/src/gate/runner/dotnet.rs:535 `Dotnet::narrows`; tomlctl/src/gate/runner/report.rs:426 `trx`
- **Source**: file:line; MS Learn selective-unit-tests (updated 2026-11-06, fetched 2026-12-09); xunit.net query-filter-language and config `methodDisplay` (Context7 /websites/xunit_net)
- **Evidence-grade**: high (code); medium (whether xUnit's MTP `--report-xunit-trx` writes `TestMethod className` is unverified)
- **Finding**: Prove dotnet checks over the FQN read from TRX `TestMethod`, not over `testName`. The display name is not reliably the FQN, and `narrows` deliberately refuses it today. `needs-plan`
- **Details**: `trx()` reads only `testName` and `outcome`, and `ReportCase.classname` is None for TRX. The VSTest Converter builds `className` and `name` from `FullyQualifiedName`. `--filter-class` and `--filter-method` are fully qualified (xUnit v3 docs), and VSTest lookups are case-insensitive. The FQN has to reach `judge` through a new id-side fact, since `GateIds` reads only the id files and `parse_log`. Files: report.rs, dotnet.rs, runner/mod.rs (`Pattern`/`Field`/parse), run_list.rs (write the FQN file), plan/gate/record.rs (`ids`/`judge`).
- **Counter**: The finding fails if xUnit's MTP TRX omits `TestMethod className`, or if VSTest's FQN for NUnit parameterised cases differs from the filter's FQN. Neither was checked against a real report.
- **Impact on plan / report**: Shapes the dotnet proof milestone. The cheaper display-name shortcut is rejected, because a custom DisplayName or `methodDisplay=method` would match the wrong set.

- **Library/API or file**: tomlctl/src/gate/runner/dotnet.rs:40 `VSTEST_REPORT`; tomlctl/src/gate/run_list.rs:778 `attempt`
- **Source**: file:line; microsoft/vstest PR #15788 and issue #880 (via search, 2026-12-09)
- **Evidence-grade**: medium
- **Finding**: A `--solution` (multi-project) dotnet gate writes every project's TRX to one fixed `LogFileName`, so only the last project survives. Its report then drops ids, and run_list.rs:778 replaces the log's failed and passed ids with that partial set.
- **Details**: `--results-directory {report_dir} --logger 'trx;LogFileName={report_name}'` is used for any scope. When the report parses, `facts.failed = ids.failed; facts.passed = ids.passed`. A proof over that set is unsound, and the rerun and flaky classification read the same truncated `failed`. A fix is a per-entry results directory with no fixed name, with every `*.trx` read and unioned.
- **Counter**: The finding fails if the SDK in use already gives each assembly its own file name (the PR merged, or MTP's deterministic names), or if the solution has only one test project. Settle it with one `dotnet test --solution` run over two projects.
- **Impact on plan / report**: Proofs under `--solution` must wait for this fix. It is also a defect in its own right, outside this lens.

- **Library/API or file**: tomlctl/src/gates_config.rs:21 `GATE_KEYS`; tomlctl/src/gate/runner/mod.rs:555 `recognise`
- **Source**: file:line
- **Evidence-grade**: high
- **Finding**: A wrapper that runs several runners cannot prove an accept check soundly with today's data. Keep it unprovable and split it into one gate per runner; proving through one wrapper would need a runner tag per id. `needs-plan` if pursued.
- **Details**: A `[[gate]]` has one `runner`. `parse_log` reads every adapter when no runner is given, and the result is untagged `Vec<String>` ids, so a vitest file regex could match a bun id. The run directory writes one `{id}.report`. An unconfigured `bun run gates` is not recognised (js.rs `runner_head` needs `bun test`), so it never enters `suites` (list.rs:341).
- **Counter**: The finding fails if the wrapper's runners produce disjoint id spaces the plan can rely on. That holds for no runner pair in js.rs.
- **Impact on plan / report**: Document "one gate per runner" in the gates config guidance rather than build multi-runner proofs.

- **Library/API or file**: tomlctl/src/plan/gate/list.rs:585 `narrow_list`; tomlctl/src/gate/run_list.rs:662
- **Source**: file:line; dotnet.rs:548 test `the_vstest_rerun_filters_by_fully_qualified_name_and_fails_on_no_tests` shows `--filter Category=Unit` dropped
- **Evidence-grade**: high
- **Finding**: Entries whose filled reruns are identical run twice. Fix this by memoising on the filled text in run_list, and by grouping in `narrow_list` with a multi-valued `narrows`. `needs-plan`
- **Details**: dotnet's `default_rerun` uses `parsed.kept` and js's uses `args.kept`, both without selection, so a gate and its filtered check get the same text for the same failed ids. `narrow_list` dedups only on the full command. `stands_for` is a `BTreeMap<String,String>`, so two entries with one command text would collapse to the last one. Files: run_list.rs, plan/gate/list.rs (`narrow_list`, `stands_for`, `full_command`, `base_list`), plan/gate/record.rs (narrow-round mapping).
- **Counter**: The finding fails if cargo or python reruns, which keep all words (cargo.rs:420), are the only reruns in use. Then no identical text arises.
- **Impact on plan / report**: Use text equality as the key, since it is sound, and do the run-list memo first because it is local.

Coverage: read in full tomlctl/src/plan/gate/list.rs and gate/runner/rerun.rs; read the relevant parts of runner/mod.rs, dotnet.rs (1-620 and its tests), js.rs (20-580), cargo.rs `narrows`/`default_rerun`, report.rs `trx`, plan/gate/record.rs (310-700), run_dir.rs `write`/`script`, run_list.rs (640-785), gates_config.rs and .claude/gates.toml. Ruled out: proving over the display name (it is not the FQN under `methodDisplay=method` or a custom DisplayName), and proving under a multi-runner wrapper (no runner tag per id).
Searched: Context7 /websites/xunit_net (MTP filter options, query filter language, methodDisplay); learn.microsoft.com selective-unit-tests (updated 2026-11-06); source.dot.net TRX Converter.cs; web search "TRX UnitTest TestMethod className" and "dotnet test solution trx LogFileName multiple projects overwrite" (vstest #880, PR #15788 open). Newest source: 2026-11-06. Unverified: whether xUnit MTP TRX writes `TestMethod`, how xUnit simple filters treat case, and how class and method filters combine.
