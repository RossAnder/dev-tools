Status: done — a .NET runner inside a wrapper gate now leaves fully qualified name files, and its checks are proved from them

```toml run-note
files_touched = ["tomlctl/src/gate/run_list.rs", "tomlctl/src/plan/gate/record.rs"]

[[deviations]]
what = "The inner runner's names are held on a new run_list.rs struct, InnerFound (ids plus Option<Qualified>), that replaces ReportIds in Attempt.inner and in inner_ids' return. They are not held in a second map beside inner."
why = "One map keyed by runner keeps a runner's ids and names together through the attempt, rerun and fix paths, which already clone Attempt.inner. A second map would need the same three clones kept in step."
means = "notes/runner-ids.md step 1: a Qualified held on Attempt beside inner"

[[deviations]]
what = "dotnet.rs was not edited. The narrowing trace found a pattern for the typical check whenever the check's start directory holds a solution."
why = "The task's detail says to fix narrowing only if narrows_through gives no pattern for a typical `dotnet test <proj> --filter-method X` check through a wrapper. Here it does, so the condition is not met."
means = "detail: fix the narrowing in dotnet.rs too if it yields no pattern"

[[deviations]]
what = "The accept test drives the real list runner (crate::gate::run_list) over a bash script that writes the MTP fixture TRX and log, then proves checks with RunDir::runner_ids and judge."
why = "The writing side is private to gate::run_list and the reading side to plan::gate::record. Only the public run_list reaches both from one test, so the test covers the whole path in one go."
means = ""

[[tangential]]
kind = "defect"
area = "tomlctl/src/gate/runner/mod.rs"
summary = "A .NET project check proved through a wrapper gate gets no assembly restriction. project_assemblies(check, gate) recognises the wrapper command, not dotnet, so it returns None, and judge matches the check's pattern against the qualified names of every project the wrapper's .NET run reported."
why = "A selection that also matches methods in another test project could be proved, or failed, by that project's results."
proposal = "In record.rs, pass project assemblies for a wrapper's inner runner computed from the check against narrows_through's whole-run Recognised: for example, have narrows_through also return dotnet::project_under_solution(check_rec, whole_rec)."

[[tangential]]
kind = "debt"
area = "tomlctl/src/gate/runner/dotnet.rs"
summary = "dotnet narrows and project_under_solution resolve a run's start directory from the process's current directory (start_dir), not from the repo root the caller passes. Whether a project check narrows through a wrapper therefore depends on where tomlctl runs and on a solution file sitting in that directory."
why = "In a repo with no solution at the start directory, a wrapper's project checks never narrow, so they are never proved and run again."
proposal = ""

[[checks]]
command = "tomlctl plan task-check --slug trustworthy-flow-runs --task 9"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/gate::run_list::tests::/) | test(/plan::gate::record::tests::(wrapper|dotnet)/)'"
result = "pass"
```

## What changed

- `tomlctl/src/gate/run_list.rs`
  - `inner_ids` now returns an `InnerFound` per runner: its `ReportIds`, plus the `Qualified` merged from every fresh report file through `dotnet::read_qualified`. That is `None` for a runner that is not .NET, or when any file cannot be read.
  - `write_qualified` is split. The new `write_qualified_beside(log, ran, …)` judges coverage on the given log bytes. `write_inner_ids` uses it to write `<id>.<runner>.log.passed.fqn`, `.ids.fqn` (only when every still-failed id has a name) and `.assemblies`, judged by `reports_cover_log` over the wrapper's own log `<id>.log`. A single-runner gate still calls `write_qualified` and behaves exactly as before.
  - The `--resume` credit copy now also copies each inner runner's `.fqn` files and `.assemblies`.
  - The existing wrapper test was updated to the new shape.
- `tomlctl/src/plan/gate/record.rs`
  - The qualified-name read in `RunDir::ids` moved into a shared `qualified_ids(log, failed, root)`.
  - `RunDir::runner_ids` now uses `qualified_ids` for a .NET runner, beside the runner's log path, instead of `then_some(None)`.
  - New test `a_dotnet_runner_inside_a_wrapper_proves_its_checks`. It runs a wrapper list whose script writes the MTP fixture TRX and log, asserts the runner's `.fqn` and `.assemblies` files, then proves `--filter-method Ns.Calc.Subtracts` (pass) and `Ns.Calc.Adds` (fail, naming the failed method) through `narrows_through` and `judge`.

## Narrowing trace

The typical check was `dotnet test tests/App.Tests --filter-method X`, under MTP, against a wrapper whose `mtp` runner matches it.

1. `whole_words` drops the selection and the project path, giving a whole run of `dotnet test` with no paths.
2. `Dotnet::narrows` then needs `project_under_solution(check, whole)`. With no paths on the whole run, that holds only when `start_dir(whole)` contains a `.sln`/`.slnx`/`.slnf`.
3. `start_dir` is the process's current directory joined with the command's `cd`. At gate record time that is the repo root, and a typical .NET repo has its solution there, so the check narrows and gets a pattern.
4. With no solution there, it gives no pattern.

The pattern is found in the typical layout, so per the detail dotnet.rs was left alone. The test pins the working case, with a solution at the check's `cd`. The dependence on the process's directory, and the missing per-project assembly restriction through a wrapper, are logged as tangential items above.

No `.claude/` file was touched. No request or question was posted.
