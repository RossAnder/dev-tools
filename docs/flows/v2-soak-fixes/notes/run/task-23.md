Status: done — a [[gate]] entry may declare `runners`, run-list writes ids per inner runner from fresh reports, and a check is proved only through the runner that claims it

```toml run-note
files_touched = [
  "tomlctl/src/gates_config.rs",
  "tomlctl/src/gate/runner/mod.rs",
  "tomlctl/src/gate/run_list.rs",
  "tomlctl/src/gate/run_dir.rs",
  "tomlctl/src/plan/gate/run_dir.rs",
  "tomlctl/src/plan/gate/list.rs",
  "tomlctl/src/plan/gate/record.rs",
  "claude/skills/tomlctl/references/gates-config.md",
]

[[deviations]]
what = "An inner runner takes an optional `format` key (`junit`, `trx` or `vitest-json`) beside `runner`, `report` and `match`; left out, it is the runner's own report format"
why = "a wrapper writes its runners' reports itself, so it may write a format other than the one tomlctl would inject for that runner (vitest as JUnit, bun as JUnit); without the key such a report could not be read"
means = "design/gate-rules.md#wrapper-gates: runners = [{ runner, report, match }]"

[[deviations]]
what = "For a glob `report`, the runner counts as written only when every file the glob matches was modified at or after the attempt's start (less 100 ms clock slack); one stale file makes the whole runner unwritten"
why = "reading only the fresh files of a glob would judge a check against a partial set of ids and could fail a proof whose tests simply had no fresh file; leaving the runner unwritten keeps its checks running as commands. The doc tells a wrapper to clear the glob's directory"
means = "constraint: an older report counts as unwritten"

[[deviations]]
what = "A wrapper narrows a check as that runner's whole run narrowed by the check's selection: the check's words less its selection words and less each word naming one of its scope's paths, recognised again by the runner's adapter. A check that another [[gate]] entry matches is not proved through a wrapper"
why = "the adapters narrow a check only against a gate command of their own runner, and pytest keeps paths in its scope rather than its selection, so the selection alone did not give a whole run"
means = "action: prove an accept check only through the inner runner whose match recognises it"

[[deviations]]
what = "When no inner runner's report was written, a wrapper's union ids are today's log ids, read with every adapter; once at least one was written, a runner with no written report adds the ids its own adapter reads from the log"
why = "keeps the log's ids standing as the constraint says, and leaves a wrapper whose reports never appear exactly on today's path"
means = "constraint: a wrapper entry also writes the union of its runners' ids"

[[tangential]]
kind = "debt"
area = "tomlctl/src/gate/runner/python.rs"
summary = "The pytest adapter maps no report to ids (its report spec is console), so a pytest runner inside a wrapper never gets per-runner id files, and its accept checks are never proved through the wrapper"
why = "a wrapper running pytest with --junitxml could prove pytest checks if the adapter mapped JUnit cases to pytest node ids"

[[tangential]]
kind = "debt"
area = "tomlctl/src/plan/gate/record.rs"
summary = "A .NET runner inside a wrapper proves nothing, since only a single-runner gate writes the fully qualified name files its proofs need"
why = "a wrapper driving dotnet test pays for its .NET accept checks twice"

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 23"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --lib -E 'test(/a_report_glob_names|a_list_round_trips|gates_config::tests|plan::gate::run_dir::tests|narrows_/)'"
result = "pass"
```

## What changed

- `tomlctl/src/gates_config.rs`: a `[[gate]]` entry may hold `runners`, a non-empty array of `{ runner, report, match, format }` tables, parsed into `InnerRunner` (with `matches`). `runner` and `runners` together are refused, as is a runner id named twice or holding characters other than letters, digits, `-` and `_` (it names id files), a bad `match` regex, a `format` of `console` or unknown, and an unknown key. Tests `wrapper_runners_are_read_in_order_with_their_reports` and `malformed_wrapper_runners_are_refused`.
- `tomlctl/src/gate/runner/mod.rs`: a wrapper entry with no `tier` is a `suite`. New `narrows_through(check, gate, config)` returns the pattern and, for a wrapper gate, the inner runner it is judged over. That runner is the one whose own id the check runs and whose `match` finds a match in the check, so a broad vitest `match` never claims a pytest check. `narrows` now delegates to it, and a non-wrapper gate keeps its path unchanged. New `report_format(runner)`. Test `wrapper_runners_narrow_a_check_only_through_its_own_runner`.
- `tomlctl/src/gate/run_dir.rs`: `ListEntry.runners: Vec<InnerReport>` (runner, report path or glob, format), read and written as `runners` on a `[[command]]` of `list.toml`, plus `runner_log_path(dir, id, runner)`, giving `<id>.<runner>.log`, whose `.passed` and `.ids` files hold one runner's ids. The round-trip test covers a wrapper entry.
- `tomlctl/src/plan/gate/run_dir.rs`: `write` carries a wrapper entry's runners into `list.toml`, each in its declared format or the runner's own, and drops a runner with neither. Test `wrapper_runners_reach_the_list_in_their_own_or_the_runners_format`.
- `tomlctl/src/gate/run_list.rs`:
  - An attempt notes its start time. `read_facts` reads each inner runner's report (`inner_ids`, `report_files` for globs) relative to the directory the list runs in, but only when it was written during the attempt.
  - The union of the runners' ids replaces the log's failed and passed ids. A runner whose report was not written adds what its adapter reads from the log.
  - After the rerun and fix logic, `write_inner_ids` writes each written runner's ids. Its failures stay failed only while the command's final failed ids hold them, so a failure a rerun recovered becomes a pass.
  - A resume credits a row only when its `runners` match, and copies the per-runner id files.
  - Tests: `wrapper_runners_write_ids_per_runner_from_reports_written_by_the_attempt` (a stale report counts as unwritten) and `a_report_glob_names_the_files_below_its_literal_directories`.
- `tomlctl/src/plan/gate/list.rs`: `proof` uses `narrows_through` and adds `"runner"` to a wrapper proof's object. Other proofs are printed as before.
- `tomlctl/src/plan/gate/record.rs`: `evaluate_proofs` takes the inner runner from `narrows_through`, or failing that from the proof's `runner`, and judges it with the new `RunDir::runner_ids`, which reads only that runner's id files. When the gate finished and that runner left none, the proof is `not_run` with "left no fresh report of its `<runner>` runner". Test `wrapper_runners_prove_each_check_from_its_own_runners_ids`: a vitest check passes from the vitest files, and a pytest check reads only the absent pytest files, even though the union names a pytest id.
- `claude/skills/tomlctl/references/gates-config.md`: a `runners` row, a **Wrapper gates** section with the file names, the freshness rule and what proves what, and the loader's refusals.

The task check passed all 10 checks (format, the dispatch tests, workspace clippy, and the accept filter `wrapper_runners`). On its first call the formatter fixed five of my files. I ran the glob test, the list round-trip test and the neighbouring `gates_config`, `plan::gate::run_dir` and `narrows_` tests narrowly by hand: 40 passed.
