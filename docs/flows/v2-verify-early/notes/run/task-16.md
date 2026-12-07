Status: done — `tomlctl plan task-check` builds, runs and records a task's own checks, and the worker view names the call

```toml run-note
files_touched = [
  "tomlctl/src/plan/task_check.rs",
  "tomlctl/src/plan/mod.rs",
  "tomlctl/src/plan/dispatch.rs",
  "tomlctl/src/cli/types/plan.rs",
  "tomlctl/src/plan/view.rs",
  "tomlctl/tests/plan_task_check.rs",
  "tomlctl/tests/plan_view.rs",
  "tomlctl/tests/it.rs",
  "tomlctl/tests/output_options.rs",
  "claude/skills/tomlctl/references/plan-task-check.md",
  "claude/skills/tomlctl/SKILL.md",
  "claude/skills/tomlctl/references/plan.md",
]

[[deviations]]
what = "Added a `--shell <path>` flag beside --list, --lock-wait-s and --budget-s, passed to the list runner's RunListOpts.shell"
why = "gate run-list's own tests pass --shell because a bare bash on Windows resolves to the WSL launcher; the task-check tests need the same handle, and the default stays bash from PATH as gate run-list finds it"
means = "the flags the detail names"

[[deviations]]
what = "A files form's kind is `format` when its [[gate]] entry has a fix form, `lint` when the gate command is tier cheap, `narrow` otherwise"
why = "The spec names the three kinds but no rule; this follows the entry's own facts. Alternative weighed: kind from the form command's own recognition, which is None for most project-declared tools"
means = "detail: kind format, lint or narrow"

[[deviations]]
what = "A fix form with neither {files} nor {file} is left off its check"
why = "Such a form would act on files the task does not hold, which the constraint forbids; filling is the only way to bound it"
means = "detail: the gate's fix form over those same files"

[[deviations]]
what = "result.json check rows carry `reason` when not_run; stdout also carries `task` and `run_dir`; noise is classed only from a `fail`, not a `timeout`"
why = "The pending tier needs the not-run reason to tell lock and budget from others; extra keys are optional. A timeout's log is cut short, so its paths say nothing about whose failure it is"
means = "design/verify.md#task-check result shape"

[[deviations]]
what = "The scope resolution (cd or --cwd, else the workspace root of --manifest-path) is a copy of the private scope_dir, workspace_root and join_rel in plan/gate/record.rs, falling back to parse_command's cd for a command the runner module does not recognise"
why = "record.rs is outside this task's files; the fallback is what lets an unrecognised `cd sub && ...` check resolve its paths"
means = "detail: resolved against the check's recognised scope"

[[deviations]]
what = "files_digest(root, &[String]) gives a missing file its path and a NUL"
why = "The detail says the path alone; the trailing NUL keeps a missing file distinct from a path prefix of the next entry, and the reference states the exact byte form"
means = "detail: a missing file contributes its path alone"

[[tangential]]
kind = "debt"
area = "tomlctl/src/plan/gate/record.rs"
summary = "scope_dir, workspace_root and join_rel now exist twice, in plan/gate/record.rs and plan/task_check.rs"
why = "The base-rerun skip and the task check must resolve a log path against the same scope; one shared pub(in crate::plan) helper would keep them from drifting"

[[tangential]]
kind = "debt"
area = "tomlctl/src/gate/mod.rs"
summary = "The #[allow(unused_imports)] on the run_list re-export can go now that plan task-check calls run_list"
why = "A stale allow hides a real unused import later"

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml --all-targets"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check (each edited leaf file; plan/mod.rs and tests/it.rs through stdin)"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-tests=fail -E 'test(/^plan_task_check::/) | test(/^plan_view::/) | test(/^output_options::/) | test(/task_check::tests/)'"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"
```

## What changed

- `tomlctl/src/plan/task_check.rs` (new): `plan task-check --slug <s> --task <n>`. It loads the task store and the plan's requests, reads the gates config through `milestone_config` (so a milestone that holds `.claude/gates.toml` is checked against HEAD), and builds the list with `gate_sets_with`: the files form of each milestone gate whose `[[gate]]` entry has one, over the task's files its `paths` match (directory entries expanded through `git ls-files`), with the fix form filled with the same files and `build_lock` from the entry or the form's own recognition; the task's worker-owned accept checks; and the task's proofs and kept gate-owned accept commands as kind `test`, with `build_lock` when the runner is unknown or not parallel-safe. Every entry is tier `task`. It clears and writes `.implement-v2-runs/<slug>/checks/task-<n>/` with `run_dir::prepare` and `run_dir::write`, calls `crate::gate::run_list` in-process with lock wait 240 s and budget 570 s by default, classes noise, takes `files_digest` after the run, overwrites `result.json` in the task-check shape, and prints the compact object with a `noise` count. The exit is 0 when every check is pass, fixed, flaky, noise, or not_run for lock or budget. `--list` prints the checks and writes nothing. `files_digest` is `pub(in crate::plan)` for the gate list's pending tier.
- `tomlctl/src/cli/types/plan.rs`: the `TaskCheck` variant and `PlanTaskCheckArgs`.
- `tomlctl/src/plan/mod.rs`, `dispatch.rs`: the module and its dispatch arm.
- `tomlctl/src/plan/view.rs`: the worker view prints `**Task check:**` naming `tomlctl plan task-check --slug <slug> --task <n>` right after the Accept block, and after `_No spec._` for a row with no spec. The human view does not print it.
- `tomlctl/tests/plan_task_check.rs` (new, in `it.rs`): nine tests over a temporary repository whose fmt and lint tools are shell scripts declared in `.claude/gates.toml`. They cover a format slip fixed, a lint failure, an own test failing, noise, a scope-relative path recorded fail, the fix scope, the lock wait, the budget and an empty list. All nine run real processes; the budget test takes about 3 s.
- `tomlctl/tests/plan_view.rs`: `task_check_line_closes_the_workers_checks_and_names_its_task`.
- `tomlctl/tests/output_options.rs`: a read case for `plan task-check --list`.
- `claude/skills/tomlctl/references/plan-task-check.md` (new), plus entries in `SKILL.md` and `plan.md` (now about 545 lines, under the 600 ceiling).

The clippy warning in `tomlctl/src/io.rs:2402` comes from a file this task does not hold.
