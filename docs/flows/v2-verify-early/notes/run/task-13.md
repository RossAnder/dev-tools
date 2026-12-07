Status: done — the gate list derives proofs, tiers, reruns and runner facts, reads the gates config at HEAD for a milestone holding it, and plan gate prints per-milestone counts

```toml run-note
files_touched = ["tomlctl/src/plan/gate/list.rs", "tomlctl/src/plan/emit.rs", "tomlctl/src/plan/approve.rs", "tomlctl/tests/plan_emit.rs", "tomlctl/tests/plan_approve.rs", "claude/skills/tomlctl/references/plan-engine.md", "claude/skills/tomlctl/references/plan.md"]

[[deviations]]
what = "A command a [[gate]] entry matches gets a rerun only from the entry's own rerun key; no default rerun is built from the entry's extra_args"
why = "The runner module exposes no runner's id-argument tail apart from a whole default rerun built from a direct command's words, so composing one through extra_args would restate runner facts in list.rs, which D4 forbids. The run-directory task, which applies extra_args to scripts, is the natural owner"
means = "detail: a default rerun exists only through the entry's rerun or extra_args"

[[deviations]]
what = "A command the runner module does not recognise is tier suite"
why = "The design leaves the tier of an unrecognised command open. Suite keeps a failing grep or wrapped check from stopping the suites or opening an uncounted pre-gate round; the cost is only that it runs after the cheap tier"
means = ""

[[deviations]]
what = "plan gate's counts are a new top-level key gate_lists, one {milestone, commands, proofs} row per milestone; tomlctl/tests/plan_approve.rs was granted to update its exact key-list test"
why = "stops rows are per gate command and the counts are per milestone; the existing test asserts the screen's exact key list"
means = ""

[[deviations]]
what = "plan emit gate-list now loads plan.toml on every full-list call, not only under --after-round"
why = "milestone_config takes the plan's requests so a granted write of .claude/gates.toml also selects the committed config"
means = ""

[[tangential]]
kind = "debt"
area = "tomlctl/src/gate/runner/mod.rs"
summary = "The runner module has no accessor for a runner's rerun-by-ids arguments on their own, so a [[gate]] entry's extra_args cannot carry a default rerun without restating per-runner facts outside the module"
why = "The run-directory writer and the gate list both need it for wrapped suite commands to get a flake rerun"

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml --all-targets"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check (list.rs, emit.rs, approve.rs, plan_emit.rs, plan_approve.rs)"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-tests=fail -E 'test(/^plan_emit::proof_/) | test(/^plan_emit::tier_/) | test(/^plan_emit::rerun_default_/) | test(/^plan_emit::gates_head_/)'"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast -E 'test(/^plan_emit::/) | test(/^plan_approve::/) | test(/^plan_run_records::/) | test(/^plan_next::/)'"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"
```

## What changed

- `tomlctl/src/plan/gate/list.rs`: `milestone_config` (pub(in crate::plan)) reads `.claude/gates.toml` at `HEAD` when a row of the milestone holds it in its `files` (directly or under a folder entry), or is granted it as a path or a write on a request, and from the working tree otherwise; a malformed config is refused. `gate_sets` keeps its signature and calls `gate_sets_with(tasks, milestone, root, &MilestoneConfig)`, which turns a gate-owned or covered, non-external accept check into a proof when `gate::runner::narrows(check, gate, &config)` gives a pattern against a suite gate of the milestone that is not held (the covered check's own gate tried first). It annotates every command and held entry with `tier`, `rerun` (stored, else the `[[gate]]` entry's, else the runner's default for an unconfigured suite), `report` `{args, format}`, `timeout_s` and `build_lock`, and orders `commands` task, cheap, suite with a stable sort. `GateSets` gains `proofs` and `config_at_head`. The narrow list copies the now-defaulted `rerun`, so a failed nextest gate with no stored template is rerun by `-- --exact {ids}`.
- `tomlctl/src/plan/emit.rs`: `gate-list` prints `proofs` and `gates_config = "head"` when they apply, passing the plan's requests to `milestone_config`.
- `tomlctl/src/plan/approve.rs`: `plan gate` gains `gate_lists`, the command and proof counts per milestone from the same list functions.
- `tomlctl/tests/plan_emit.rs`: existing gate-list tests compare entries less their runner facts and expect the cheap gate first; the narrow test expects the nextest default rerun; new tests `proof_*`, `tier_*`, `rerun_default_*`, `gates_head_*`.
- `tomlctl/tests/plan_approve.rs` (granted by request Q5): the key-list test includes `gate_lists` and asserts its rows.
- References: the gate-list keys in `plan-engine.md`; the `gate_lists` row under `plan gate` in `plan.md` (535 lines, under the ceiling).

Request Q5: path `tomlctl/tests/plan_approve.rs`, granted by the orchestrator.

The build was briefly broken by a sibling's in-flight edit to `tomlctl/src/gate/run_list.rs` (a private `clear_lock` import); it cleared on its own before the tests ran. The clippy warning left at `tomlctl/src/io.rs` is not in this task's files.
