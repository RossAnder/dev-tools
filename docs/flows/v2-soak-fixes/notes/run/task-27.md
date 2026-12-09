Status: done — one closing-run predicate decides when a covering narrow pass closes a milestone, `close = "full"` opts out, and an accept on a covering narrow run is taken

```toml run-note
files_touched = [
  "tomlctl/src/plan/gate/list.rs",
  "tomlctl/src/plan/gate/record.rs",
  "tomlctl/src/plan/next.rs",
  "tomlctl/src/gates_config.rs",
  "glimpse/src/model/plan.rs",
  "glimpse/src/plan_state.rs",
  "claude/skills/tomlctl/references/gates-config.md",
  "claude/skills/tomlctl/references/plan-run.md",
  "tomlctl/src/tasks/snapshot.rs",
  "tomlctl/src/plan/mod.rs",
]

[[deviations]]
what = "gate_passed now also counts a full run that failed only on routed base failures, and any run of a round an `accept` settled, not just a full pass or a covering narrow pass"
why = "the constraint says gate_passed and plan next never disagree, and plan next already treated both of those as passed; plan next now reads its `passed` from gate_passed itself, so the two cannot drift. The other option, leaving gate_passed narrower, would have left `plan run gate` printing false where `plan next` moves on to commit"
means = ""

[[deviations]]
what = "the snapshot writes a milestone's `gate_passed` key only when it is true; glimpse reads a missing key as false"
why = "tasks_snapshot pins each milestone object exactly, and the tasks-store.md snapshot row lists the keys, and neither file is this task's. Writing the key only when true keeps both valid for every milestone that has not passed. Writing it every time would mean editing that test and that doc"
means = ""

[[deviations]]
what = "condition (d) compares only the gate list's `commands` against F's commands, not its `held` entries; condition (f) treats a milestone as following this one when it is not upstream of it and its schedule state is neither `done` nor `empty`, so deferred milestones count"
why = "a plan-held external gate is never owed by a full record, so F usually has no row for it, and requiring one would stop every milestone that has an external gate from ever closing on a narrow pass. The store has no schedule-order list, so 'follows' is worked out from `tasks::milestones::upstream` and `schedule`"
means = ""

[[deviations]]
what = "an `accept` of a narrow run is taken only when that run has a failing command as well as meeting (a), (c), (d) and (e); a narrow run that passed still gets the earlier --after-round refusal"
why = "a run that passed has nothing to accept, and the refusal keeps the existing narrow_run_passing_does_not_pass_the_gate test (plan_run_records.rs) valid without editing it"
means = ""

[[tangential]]
kind = "debt"
area = "claude/skills/tomlctl/references/tasks-store.md"
summary = "the snapshot `milestones` row says each object holds only id, gates, elaboration, defer_reason, after and gate_probes; it now also carries `gate_passed: true` for a milestone whose gate stands passed"
why = "a reader of the reference will not know about the key that glimpse's Milestones section reads"

[[tangential]]
kind = "debt"
area = "tomlctl/src/plan/schema.rs"
summary = "the GateScope vocabulary doc says a narrow run 'can never pass the gate', which the closing-run rule now contradicts"
why = "a stale doc comment on the schema type misleads whoever edits the gate code next"

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 27"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check tomlctl/src/tasks/snapshot.rs (and stdin form for tomlctl/src/plan/mod.rs)"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^tasks_snapshot::/) | test(/^plan_next::/) | test(/^plan_run_records::/) | test(/^gate_replay::/)'"
result = "pass"

[[checks]]
command = "cargo test --manifest-path glimpse/Cargo.toml --bin glimpse -- model::plan plan_state"
result = "pass"
```

## What changed

- `tomlctl/src/plan/gate/list.rs`: adds `Closing`, which holds the rule's facts (order, outcome, coverage, commands, rows, later, close_full), plus `Closing::closes` (all hold and `close` is not `full`) and `Closing::accepts` ((a), (c), (d) and (e)). Adds `closing_run(plan, tasks, run, root)`, which judges a narrow run R against F, the milestone's latest full run before it. `gate_passed(plan, tasks, milestone, root)` is now the one reading of where a gate stands, and `plan run gate`, `plan next` and the snapshot all call it. `only_routed_base` and its `is_base_failure` move here from next.rs so the rule can use them. The new unit tests in `closing_run_tests` check each condition failing, all of them holding, `close = "full"`, and a full run.
- `tomlctl/src/plan/gate/record.rs`: the record prints `gate_passed` from the new function. `--accept` of kind `accept` on a narrow run is taken when the run failed and `closing_run(..).accepts()` holds; otherwise it gets the narrow refusal, reworded but still naming `--after-round`. The new `accept_narrow_*` unit tests cover this.
- `tomlctl/src/plan/next.rs`: a passing narrow run that the rule lets stand no longer gives step `gate`, and `passed` is now `!gated || gate_passed(..)`.
- `tomlctl/src/gates_config.rs`: new top-level `close` key, `"covered"` (the default) or `"full"`, read into `GatesConfig::close_full`.
- `tomlctl/src/tasks/snapshot.rs` (granted, Q8 p1): each milestone entry carries `gate_passed: true` when the function says so. The root is taken from the store path, and any error reads as false.
- `tomlctl/src/plan/mod.rs` (granted, Q8 p2): re-exports `gate::list::gate_passed`.
- `glimpse/src/model/plan.rs` and `glimpse/src/plan_state.rs`: `Milestone.gate_passed` (serde default false), and `gate_standing(rounds, passed)` reads `pass` when tomlctl says the gate stands.
- References: `gates-config.md` documents `close`. The Narrow runs section of `plan-run.md` sets out the closing-run rule, and the Gate acceptances section covers accepting a narrow run.

Request Q8: p1 `tomlctl/src/tasks/snapshot.rs` granted; p2 `tomlctl/src/plan/mod.rs` granted.

The task check covered all ten of its checks. The two granted files are outside its file set, so I format-checked them by hand. I also ran by hand the integration modules nearest the behaviour change, plus glimpse's model and plan-state tests.
