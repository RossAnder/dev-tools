Status: done — the planner's references teach the derived proof, the run-everything gate, the gates config, the base dry run and the gate list sizes; the two stale worker-build refusals are gone

```toml run-note
files_touched = [
  "claude/skills/plan-v2-engine/references/write-and-prove.md",
  "claude/skills/plan-v2-engine/references/prove.md",
  "claude/skills/plan-v2-engine/references/approve.md",
  "claude/skills/tomlctl/references/tasks-store.md",
  "claude/skills/tomlctl/references/tasks-write.md",
  "claude/skills/tomlctl/references/plan.md",
]

[[deviations]]
what = "Also reworded one sentence of plan.md's worker view description, 'A worker runs the worker checks and no other', to point at the accept owner table"
why = "With plan task-check a worker also runs gate-owned test checks, so the sentence contradicted the corrected owner table; the rule is stated once, in tasks-store.md"
means = ""

[[deviations]]
what = "The proof-unreadable guidance names the plan/proof-unreadable class, which plan check raises only for run_by covered entries"
why = "The task detail says 'a test check the plan check reports as unreadable'; plan.md's class table shows the class is covered-only, so the rule is phrased against the class itself, and a plain gate-owned check the module cannot read simply stays a command"
means = ""

[[tangential]]
kind = "debt"
area = "tomlctl/src/tasks/schema.rs"
summary = "The doc comment on Accept::owner_problem still says 'A worker never runs a check that builds', though the function accepts that pairing and a unit test asserts it may"
why = "A stale comment beside the code the corrected references now describe; the next reader of owner_problem gets the old rule"

[[checks]]
command = "grep -q 'gates.toml' claude/skills/plan-v2-engine/references/write-and-prove.md && grep -q 'dry-run' claude/skills/plan-v2-engine/references/prove.md && ! grep -q \"a worker's own narrow run of such a test is named in\" claude/skills/plan-v2-engine/references/write-and-prove.md"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"

[[checks]]
command = "tomlctl plan task-check --slug v2-verify-early --task 24"
result = "pass"
```

## What changed

- `claude/skills/plan-v2-engine/references/write-and-prove.md`: CI parity now also proposes `.claude/gates.toml` entries in the same question round (a `runner` entry for each wrapped test gate, a `files`/`paths` form with a `fix` form for a format or lint gate with no named-files form), records them in the same `cost` decision, and says an entry a milestone's own task adds takes effect from the next milestone. Gate metadata says a suite gate is written in its run-everything form (the gate adds the argument for a recognised runner, and for a wrapped one only through `extra_args`), `--gate-rerun` is only an override, and adds `--base-overlay` and `--base-cleanup` beside links and copies. The spec rules: `writes_build` absent means gate-owned (no longer "runs only at the gate"); a test accept check is its narrow command and nothing more, with a proof derived by the gate list and a run by the worker's task check; a `plan/proof-unreadable` check gets a gates.toml entry or is left gate-owned; `covered` is kept for a check whose command is the milestone gate itself; the "worker's own narrow run is named in detail" sentence is gone; a row never tells a worker to run a build, a suite or a formatter. The worked example says why its nextest entry is right as written.
- `claude/skills/plan-v2-engine/references/prove.md`: both "tomlctl never runs a stored command" sentences restated to the direction's stance (tomlctl executes only run-directory scripts written from an approved plan's checks and the gates config; you run probes, after reading the script). The hang clause now says dropping `writes_build = false` makes the check gate-owned, run by the worker's task check and the gate. New paragraphs: a `gate base add --dry-run` per milestone with base declarations, and reading `plan gate --select gate_lists` for each milestone's command and proof counts.
- `claude/skills/plan-v2-engine/references/approve.md`: the Built part of the approval screen shows each milestone's gate list size from `gate_lists`.
- `claude/skills/tomlctl/references/tasks-store.md`: the accept owner table says what `plan emit gate-list` and `plan task-check` do with each owner (worker: task-check kind `accept`, gate list only as a pending task check; gate: proof when readable else command, task-check kind `test`, external ones held; covered: proof when readable, else skipped and run by neither).
- `claude/skills/tomlctl/references/tasks-write.md` and `claude/skills/tomlctl/references/plan.md`: removed the clause saying `run_by = "worker"` on a building check is refused; `Accept::owner_problem` in `tomlctl/src/tasks/schema.rs` accepts it, as notes/early-checks.md found. plan.md stays at 543 lines.

Every verb and flag named was checked against the installed binary: `gate base add --dry-run --overlay`, `plan milestone add --base-overlay --base-cleanup`, and `plan gate --select gate_lists`, which printed counts for this flow.
