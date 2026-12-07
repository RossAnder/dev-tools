Status: done — execution stance restated in probes.rs, gate.md and plan-probes.md; nine capabilities added; tomlctl bumped to 0.30.0 with the root Cargo.lock refreshed

```toml run-note
files_touched = ["tomlctl/src/plan/probes.rs", "tomlctl/src/cli/types/mod.rs", "tomlctl/tests/capabilities.rs", "tomlctl/README.md", "tomlctl/Cargo.toml", "Cargo.lock", "claude/skills/tomlctl/references/gate.md", "claude/skills/tomlctl/references/capabilities.md", "claude/skills/tomlctl/references/plan-probes.md"]

[[deviations]]
what = "The stance text in gate.md adds that `gate run` runs only the command its caller writes after `--`, on the caller's own command line, beside the user's confirmed wording."
why = "The constraint says the stance claims nothing the code does not do; tomlctl/src/gate/run.rs runs the argv after `--`, which is no script in a run directory, so the bare sentence 'tomlctl executes only script files in the run directory' would overclaim for that verb."
means = "the detail's stance wording"

[[deviations]]
what = "Did not run the capabilities nextest the detail lists before returning."
why = "Its accept entry is marked Run by: gate with Writes build: yes, and the worker procedure forbids running a gate-owned check that builds; the milestone gate's full suite covers it."
means = "detail: run cargo nextest ... test(/^capabilities::/) before returning"

[[deviations]]
what = "Bumped the version pin in tests/capabilities.rs (capabilities_version_matches_cargo_toml) and the README sample block's version from 0.29.0 to 0.30.0."
why = "The pin is a literal that must move with tomlctl/Cargo.toml or the capabilities tests fail; both files are this task's."
means = ""

[[checks]]
command = "! grep -q 'never runs a stored command' tomlctl/src/plan/probes.rs"
result = "pass"

[[checks]]
command = "grep -q '\"plan_task_check\"' tomlctl/src/cli/types/mod.rs && grep -q '\"gate_run_list\"' tomlctl/src/cli/types/mod.rs"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check tomlctl/src/plan/probes.rs tomlctl/tests/capabilities.rs; rustfmt --edition 2024 --check < tomlctl/src/cli/types/mod.rs"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-tests=fail -E 'test(/^capabilities::/)'"
result = "not-run"
```

## What changed

- `tomlctl/src/plan/probes.rs`: the module header no longer says tomlctl never runs a stored command. It says `plan probes` executes nothing (the caller runs the script, each check one single-quoted word, skipped rows absent), and that tomlctl runs a stored command only as a script it wrote into a gate call's run directory, from the approved plan's checks and the forms in `.claude/gates.toml` read at `HEAD` by a milestone that changes it, the approved plan bounding what `Bash(tomlctl *)` lets run. Checked against `gates_config::load_at_head` and `milestone_config` in `plan/gate/list.rs`, which picks the HEAD read when a milestone row holds or is granted the config.
- `claude/skills/tomlctl/references/gate.md`: a new `What tomlctl executes` section with its contents entry, stating the stance: `gate run-list` and `plan task-check` run `<id>.sh`/`<id>.fix.sh` written by `plan emit gate-list --run-dir` or `plan task-check` (via `plan/gate/run_dir.rs`) and the `<id>.rerun.sh` the runner writes; the sources of those scripts; `gate run` runs only its caller's `--` argv; the plan as boundary; `plan probes` executes nothing.
- `claude/skills/tomlctl/references/plan-probes.md`: the old stance paragraph restated the same way, linking the gate.md section.
- `tomlctl/src/cli/types/mod.rs` FEATURES, `tomlctl/tests/capabilities.rs` pinned list, the README sample block and feature table, and `references/capabilities.md`: the nine names `gates_config`, `gate_runner`, `gate_extract`, `gate_run_list`, `gate_base_overlay`, `plan_gate_proofs`, `plan_task_check`, `plan_view_latest_holder`, `plan_request_declared_configs`.
- `tomlctl/Cargo.toml` 0.29.0 -> 0.30.0; root `Cargo.lock` refreshed with `cargo update -p tomlctl --offline` (only the tomlctl entry changed); version pins in tests/capabilities.rs and the README sample bumped to match.

The capabilities nextest is left to the gate, as its accept entry says; the dispatch subset passed, 56 tests.
