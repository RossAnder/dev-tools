Status: done — plan emit gate-list --run-dir writes list.toml and one script per command, with --timeout-s, --hold, --held and --base

```toml run-note
files_touched = [
  "tomlctl/src/plan/gate/run_dir.rs",
  "tomlctl/src/plan/gate/mod.rs",
  "tomlctl/src/plan/gate/list.rs",
  "tomlctl/src/plan/emit.rs",
  "tomlctl/src/cli/types/plan.rs",
  "tomlctl/tests/plan_emit.rs",
  "claude/skills/tomlctl/references/plan-engine.md",
]

[[deviations]]
what = "A base list gives a timed-out command no entry at all, not a skip entry"
why = "plan run gate --base (record_base in tomlctl/src/plan/gate/record.rs) answers only the commands whose outcome is fail, and plan-run.md Base reruns says the same; a skip entry for a timeout would make the row count differ and the record refuse the call. gate-fix.md also says a timeout is not among the base rerun's commands. The outcome, blocks answering the failing commands one for one as the record reads them, is met."
means = "detail: one that timed out is written as an entry with skip = true"

[[deviations]]
what = "The fix-script case is a lib unit test, plan::gate::run_dir::tests::run_dir_a_fix_is_written_to_the_list_and_its_own_script, not a plan_emit::run_dir_* test"
why = "No CLI path sets a fix yet (a gate's own command never carries one; plan task-check, which will, is not built), so a black-box test cannot reach it."
means = "detail: tests in tests/plan_emit.rs named plan_emit::run_dir_* (... a fix script)"

[[deviations]]
what = "A wrapped command's run-everything argument comes from recognise(command, &GatesConfig::default()), used only when that runner equals the [[gate]] entry's runner and the run stops early; no default rerun is added through extra_args"
why = "recognise leaves stops_early false and run_all none for a configured match, so the module answers the native run_all only without the config. A default rerun template is a whole command built from the parsed words, with no argument part that could go into {args}; the list's rerun key stays what the gate list's annotate gives (the entry's own rerun or none). Alternatives were a new runner-module accessor (outside this task's files) or parsing run_all by hand (against D4)."
means = ""

[[deviations]]
what = "Report arguments are inserted by with_run_all on a clone of the Recognised whose run_all is the filled report arguments"
why = "The insertion point (before any ` -- `, else after the words) depends on Command::run_end, which is private to gate::runner; reusing with_run_all keeps one implementation of the insertion point and needs no edit outside this task's files."
means = "required: add run-everything arguments through gate::runner::with_run_all (kept); report arguments are not placed by any named function"

[[deviations]]
what = "--run-dir refuses a directory that already holds files"
why = "record.rs RunDir::load reads <id>.log.passed files from the blocks file's directory, so a leftover log would be read as this run's. A new or empty directory is accepted and created when absent."
means = ""

[[deviations]]
what = "Base entries carry no tier; a narrow --run-dir entry takes the tier, budget and build lock of the full command its narrows names, and a fix row's check the runner module's tier for its own text"
why = "gate run-list stops a later tier after a failing one, and a base rerun must answer every failing command; a narrow round still runs cheap checks before suites."
means = ""

[[deviations]]
what = "--timeout-s is an Option<u64>, the 900 default applied in code, requiring --run-dir"
why = "A clap default value would not trigger requires = run_dir, and the flag means nothing without a directory."
means = ""

[[tangential]]
kind = "debt"
area = "tomlctl/src/io.rs"
summary = "cargo clippy reports one needless_bool-style warning (an if guard returning a bool literal) in io.rs around the PermissionDenied/Interrupted check"
why = "It shows in every worker's compile check and is not from this flow's tasks."

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml --all-targets"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check tomlctl/src/plan/gate/run_dir.rs tomlctl/src/plan/gate/list.rs tomlctl/src/plan/emit.rs tomlctl/src/cli/types/plan.rs tomlctl/tests/plan_emit.rs"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check < tomlctl/src/plan/gate/mod.rs"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-tests=fail -E 'test(/^plan_emit::run_dir_/)'"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-tests=fail -E 'test(/^plan_emit::/)'"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- plan::gate::run_dir"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"
```

## What changed

- `tomlctl/src/plan/gate/run_dir.rs` (new): `RunEntry` (command, source, tier, runner, rerun, locks,
  timeout_s, build_lock, fix, skip) with `from_list` over a printed gate-list entry; `prepare`, which
  resolves the directory inside the repository (nearest existing ancestor canonicalised, no `..` past
  it, never the root itself), refuses a used directory and creates it; and `write`, the one function
  over a list of entries that writes `list.toml` (`keep_going`, `transient`, and per command `id`,
  `command` as stored, `source`, `runner`, `tier`, `timeout_s`, `rerun`, `locks`, `build_lock`,
  `[command.report]` with an absolute path, `fix`, `skip`) and `<id>.sh` / `<id>.fix.sh`. The script
  is the stored command with `with_run_all` applied when the suite stops early, then the report
  arguments from `fill_report_args(&ReportSpec, <dir>/<id>.report)`; for a `[[gate]]` match both go
  only through `extra_args`'s `{args}`, and nothing is added without `extra_args`. `plan task-check`
  can reuse `prepare` and `write` as they stand.
- `tomlctl/src/plan/gate/mod.rs`: `pub(super) mod run_dir`.
- `tomlctl/src/plan/gate/list.rs`: `narrow_run_entry` (a narrow entry with its full command's facts)
  and `base_list` (one entry per `fail` command of the round's latest run, in order; a skip for
  `base = "skip"`, a held command and a forward accept check; then the `base_cleanup` entry of tier
  `cleanup`, `source = "base-cleanup"`).
- `tomlctl/src/plan/emit.rs`: `gate_list` takes `--run-dir`, `--timeout-s`, `--hold`, `--held` and
  `--base`; `--hold` must equal a listed command byte for byte; written entries are printed with their
  `id`, plus `run_dir`. Printed commands are otherwise unchanged. Module and verb docs updated.
- `tomlctl/src/cli/types/plan.rs`: the five flags; `--timeout-s`, `--hold` and `--held` require
  `--run-dir`, `--base` requires `--run-dir` and `--narrow`, and `--held` conflicts with `--base`.
- `tomlctl/tests/plan_emit.rs`: thirteen `plan_emit::run_dir_*` tests (files written, default budget,
  absolute report path, refusal outside the repo or of a used directory, `run_all` for a fail-fast,
  a profile-naming and a wrapped nextest gate, narrow, held, hold, base with skips and cleanup).
- `claude/skills/tomlctl/references/plan-engine.md`: synopsis lines, a row per flag in the gate-list
  table, and a new "Run directories" section.

Everything ran with no other row in flight, so the run_dir nextest check ran with the build to itself.
