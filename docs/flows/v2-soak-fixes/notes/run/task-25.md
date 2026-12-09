Status: done — narrow lists drop commands the milestone no longer owns and print them under `dropped`; a `--no-build` test brings its build gates, first in a narrow list and in a `setup` tier at base

```toml run-note
files_touched = [
  "tomlctl/src/plan/gate/list.rs",
  "tomlctl/src/gate/runner/dotnet.rs",
  "tomlctl/src/gate/runner/mod.rs",
  "tomlctl/src/gates_config.rs",
  "tomlctl/src/gate/run_list.rs",
  "claude/skills/tomlctl/references/gates-config.md",
  "claude/skills/tomlctl/references/plan-engine.md",
  "tomlctl/src/plan/emit.rs",
  "tomlctl/tests/plan_emit.rs",
  "tomlctl/tests/gate_run_list.rs",
]

[[deviations]]
what = "`SETUP_TIER` (\"setup\") is defined in `gates_config.rs`, next to `Tier`, not in `gate/run_dir.rs` beside `CLEANUP_TIER`"
why = "`gate/run_dir.rs` is not this task's file, and `gate::run_list` is a private module, so `plan::gate::list` cannot import a constant from it. `gates_config` is visible to both. The other choice was to repeat the literal in both files."
means = ""

[[deviations]]
what = "`narrow_list` keeps its signature and returns the filtered list. A new `narrow_owned` returns `{commands, dropped}`, and a private `narrow_unfiltered` holds the old body, which `stands_for` reads."
why = "record.rs (a sibling's file) calls `narrow_list` for the owed commands. Keeping the signature leaves that file untouched, and stands_for still reads the unfiltered run as the constraint requires."
means = ""

[[deviations]]
what = "A `needs` command that the milestone's `gates` does not list is ignored, and build gates are returned in `gates` order"
why = "The design says the `needs` key names gate commands. Running a command the milestone does not own would contradict the ownership rule this same task adds."
means = ""

[[deviations]]
what = "A dropped entry is printed with the full command it stood for, `{command, source, reason: \"unowned\"}`. A shared entry loses only its unowned `narrows` members."
why = "The full command is the one the user moved out of the milestone. The filled rerun text would not name it."
means = ""

[[deviations]]
what = "When a setup entry does not pass, whether it failed, timed out or was not run, every later entry is recorded `not_run` with reason `tier`. A later setup entry is stopped too."
why = "Without its build, every later command would fail for the wrong reason. Reusing the existing tier reason means run_dir.rs needs no new reason."
means = ""

[[tangential]]
kind = "debt"
area = "tomlctl/src/plan/gate/list.rs"
summary = "narrow_list and gate_sets read the gates config with no request grants (milestone_config(tasks, &[], ...)), while emit's full list passes plan.requests. A milestone granted .claude/gates.toml can then judge ownership and build carry-over against a different config than its full list used."
why = "When the two configs differ, narrow ownership or build carry-over could disagree with the full list"

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 25"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^plan_emit::(narrow_|run_dir_|base_)/) | test(/^gate_run_list::/) | test(/^gate_replay::/) | test(/^plan_run/)'"
result = "pass"
```

## What changed

- `tomlctl/src/plan/gate/list.rs`:
  - `narrow_owned` builds the old list through `narrow_unfiltered`. It keeps only the full commands the milestone still owns: those in the full list's `commands` or `held`, the check behind each proof, and each `task_check::build` command for the milestone's rows. The rest are recorded under `dropped`.
  - It then puts every needed build gate first, in `gates` order. An entry already in the list moves to the front; any other is added with its full-list `source`, `rerun` and `locks`.
  - `base_list` puts the build gates its running rows need first, in tier `setup`. A failing command that the narrow list dropped becomes a `skip` placeholder, so the rows still line up.
- `tomlctl/src/gate/runner/mod.rs`:
  - `Recognised.needs_build` is new.
  - `build_gates(command, gates, config)` returns the gates a command needs built first. A `[[gate]]` entry's `needs` decides it when present. Otherwise, for `dotnet test --no-build`, it is the dotnet `build`/`msbuild` gates before the command, or all of them when the command is not itself a gate.
- `tomlctl/src/gate/runner/dotnet.rs`:
  - `skips_build` and `is_build` are new.
  - A recognised `--no-build` command sets `needs_build`.
- `tomlctl/src/gates_config.rs`:
  - New `[[gate]]` key `needs`: an array of non-blank strings.
  - New `SETUP_TIER` constant.
- `tomlctl/src/gate/run_list.rs`: a setup entry that does not pass leaves every later entry `not_run` (reason `tier`). Setup entries write no block.
- `tomlctl/src/plan/emit.rs` (granted, request Q7): `--narrow` prints `dropped` when it is not empty. This applies to the plain, `--run-dir` and `--base` forms.
- Docs:
  - `gates-config.md` gains the `needs` key, a **Build carry-over** section and a loader rule.
  - `plan-engine.md` gains `dropped` and the ownership and build paragraphs, plus the base `setup` tier. The line about the `round:<n>` source is removed.
- Tests:
  - `plan_emit::narrow_owned_drops_a_gate_the_milestone_no_longer_lists` and `narrow_owned_prints_no_dropped_key_when_every_command_is_owned`.
  - `plan_emit::narrow_build_puts_the_dotnet_build_before_a_no_build_test` and `narrow_build_runs_first_in_a_setup_tier_at_base`.
  - `gate_run_list::narrow_build_setup_failure_leaves_every_later_entry_not_run` and `narrow_build_setup_pass_writes_no_block_and_the_rest_line_up`.
  - Unit tests in `runner/mod.rs` (`narrow_build_gates_come_from_needs_or_an_earlier_dotnet_build`) and `gates_config.rs` (`narrow_build_needs_are_read_and_checked`).

Request Q7: all three paths were granted (`tomlctl/src/plan/emit.rs`, `tomlctl/tests/plan_emit.rs`, `tomlctl/tests/gate_run_list.rs`). The task check's formatter does not cover the granted files, so I checked them with `rustfmt --edition 2024 --check` on stdin and fixed the two layout diffs it reported by hand.
