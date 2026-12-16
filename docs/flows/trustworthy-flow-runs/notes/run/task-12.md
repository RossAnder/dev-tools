Status: done — one report read per attempt, a default rerun for declared gates with {args}, one tail and write_ids

```toml run-note
files_touched = [
  "tomlctl/src/gate/runner/mod.rs",
  "tomlctl/src/gate/runner/report.rs",
  "tomlctl/src/gate/runner/cargo.rs",
  "tomlctl/src/gate/runner/python.rs",
  "tomlctl/src/gate/runner/js.rs",
  "tomlctl/src/gate/runner/dotnet.rs",
  "tomlctl/src/gate/extract.rs",
  "tomlctl/src/gate/run_list.rs",
  "tomlctl/src/gate/run_dir.rs",
  "tomlctl/src/plan/gate/list.rs",
  "claude/skills/tomlctl/references/plan-engine.md",
  "claude/skills/tomlctl/references/gates-config.md",
]

[[deviations]]
what = "The runner's rerun-by-ids arguments are an Adapter method keyed by runner id (rerun_args(runner)), exposed as runner::rerun_args(runner), not derived from a parsed command"
why = "A wrapped command's words are not the runner's own, so nothing can be parsed from them; the args depend only on the runner, like Adapter::report(runner). Each direct default_rerun now builds its tail from the same method (cargo, python, js) or the same constants (dotnet), so there is one source"
means = "expose the runner's rerun-by-ids arguments on their own in runner/mod.rs"

[[deviations]]
what = "For .NET, the declared-entry rerun arguments take the several-projects form: VSTest `--filter {ids_filter:FullyQualifiedName}` with no TreatNoTestsAsError, MTP `-- --ignore-exit-code 8 --filter-method {ids_methods}`"
why = "A wrapped command's project count cannot be read; setting no-tests-is-an-error would fail every project holding no failed test, which the direct form already avoids for a solution run. Alternative weighed: give .NET wrappers no default rerun, which leaves B-55d0371b open for them"
means = ""

[[deviations]]
what = "Fixed the expected order in python.rs test an_errored_setup_is_a_failed_id"
why = "It failed before this task's edits: parse_log collects ids in a BTreeSet, so failed ids are always sorted and pkg/tests/test_c.py comes first. The test came in with task 6 and would have failed the milestone gate"
means = ""

[[tangential]]
kind = "defect"
area = "tomlctl/src/plan/gate/run_dir.rs"
summary = "rerun_with_report inserts a declared wrapper's report arguments before the first ` -- ` of its rerun (insert_args via with_run_all), so a rerun shaped `just web -- {ids}` gets them as the wrapper's own flags rather than through extra_args"
why = "For a declared entry with a report-writing runner (vitest, .NET) the narrow rerun can pass report flags to the wrapper, which may reject them; this applies to declared reruns and to the new default alike"
proposal = "For a configured recognised command, fill the report arguments into the rerun the way script() does, or leave a declared rerun without report arguments"

[[checks]]
command = "tomlctl plan task-check --slug trustworthy-flow-runs --task 12"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast -E 'test(/^gate::/) | test(/rerun_default_comes_from_the_runner/) | test(/^plan::gate::list::/)'"
result = "pass"
```

## What changed

- `tomlctl/src/gate/runner/report.rs`: `failed_duration_s(path, format)` became `failed_duration(&[ReportCase])`, summing over cases already read; its test reads the fixtures once and sums them.
- `tomlctl/src/gate/runner/mod.rs`: new `ReportRead {ids, failed_duration_s}` and `read_report_facts`, one read giving both; `read_report_ids` now wraps it. New Adapter method `rerun_args(runner)` and the accessor `runner::rerun_args(runner)`.
- `cargo.rs`, `python.rs`, `js.rs`, `dotnet.rs`: each implements `rerun_args`; the direct `default_rerun` builds its tail from it (dotnet from the new `VSTEST_RERUN` and `MTP_RERUN` constants). Direct reruns are unchanged; the existing default_rerun tests pass.
- `tomlctl/src/gate/run_list.rs`: `read_facts` reads the entry's report once through `read_report_facts` and returns the failed duration, carried on `Attempt`; the rerun estimate uses it instead of reading the report a second time. Its own `tail` and `TAIL_LINES` are removed.
- `tomlctl/src/gate/run_dir.rs`: now holds the one `tail` and `TAIL_LINES`, with the union of both former tail tests.
- `tomlctl/src/gate/extract.rs`: uses `run_dir::{write_ids, IdFile, tail, TAIL_LINES}`. The id files and the printed lines are byte-identical (same paths `.ids`/`.passed`, same body, same tail).
- `tomlctl/src/plan/gate/list.rs`: `annotate` fills a declared `[[gate]]` entry's missing rerun with `declared_rerun`: the command, a space, then `extra_args` with `{args}` replaced by the runner's rerun arguments. An entry with no `extra_args`, or one holding no `{args}`, or no runner with a rerun form, keeps no rerun, so `tests/plan_emit.rs`'s `just test` case keeps its verdict. New test `a_gate_entry_without_a_rerun_gets_its_runners_default`.
- `gates-config.md`: the `rerun` key row describes the default. `plan-engine.md`: the `rerun` row names it in the same line, so the file stays at 598 lines.
