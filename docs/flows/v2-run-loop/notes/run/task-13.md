Status: done — `plan next` prints settle, milestone, step and round for an approved plan, and plan stage's stage and next on every plan

```toml run-note
files_touched = ["tomlctl/src/plan/next.rs", "tomlctl/src/plan/stage.rs", "tomlctl/src/plan/dispatch.rs", "tomlctl/src/plan/mod.rs", "tomlctl/src/cli/types/plan.rs", "tomlctl/tests/plan_next.rs", "tomlctl/tests/it.rs", "tomlctl/tests/output_options.rs", "claude/skills/tomlctl/references/plan-engine.md"]

[[deviations]]
what = "A committed milestone whose reconcile rule still holds is picked ahead of plan emit schedule's pick"
why = "Once its rows carry the commit stamp, schedule marks a milestone done and picks the next one, so the design's milestone rule alone could never report the reconcile step"
means = "design/verbs.md#where-a-run-stands milestone rule (schedule's pick, else the first unstamped)"

[[deviations]]
what = "Added a rule for rows left in-progress: drain while an implement:<id> run of the milestone is open, launch otherwise"
why = "The table has no rule for that case, and without one the later rules would report gate or commit while a worker still holds a row; the pre-flight sets stale in-progress rows back to pending"
means = "design/verbs.md step rules table"

[[deviations]]
what = "The output always carries stage and next, approved or not, and an empty settle plus null milestone, step and round on an unapproved plan"
why = "One shape for every plan; on an approved plan stage and next are plan stage's own (approved/running/done, none or plan drift)"
means = "design/verbs.md: stage and next printed only for a plan not yet approved"

[[deviations]]
what = "reconcile holds when a linked finding (fixes or settles) is still status scheduled into this flow with apply_task naming a row of the milestone, not merely 'not resolved'"
why = "That is exactly what review reconcile moves; a fixed finding reopened or dismissed is not resolved yet reconcile would never change it, so 'not resolved' would report reconcile forever"
means = "design/verbs.md reconcile rule"

[[deviations]]
what = "'Routed base failures' reads as failing commands that are base failures named by a base gate_accept of the milestone; a visual pass that passed reads as a visual:<id> run finished ok after the latest gate run"
why = "Only those records exist in the stores: a backlogged-only base failure and inspector verdicts are not recorded in plan.toml or tasks.toml"
means = "design/verbs.md gate-fix and visual rules"

[[deviations]]
what = "Added a test beyond the listed ones: fix rows of the next round, once done, give gate"
why = "Pins the gate-fix rule's parenthetical, which a separate code path handles"
means = ""

[[tangential]]
kind = "question"
area = "tomlctl/src/plan/next.rs"
summary = "After a reproduce fix row is done the table gives gate, not a second reproduce check, since reproductions already exist and the row addresses the finding"
why = "apply-rows.md relaunches the reproduce check once those rows are done; a rule for it would need reproduction timestamps or rounds per finding, which ReproduceState does not expose"

[[tangential]]
kind = "question"
area = "tomlctl/src/plan/next.rs"
summary = "A failed last visual round that mints no rows and is not accepted reads as commit, since no store records inspector verdicts"
why = "The engine leaves such a milestone uncommitted; plan next cannot tell it from a passed visual pass"

[[tangential]]
kind = "debt"
area = "claude/skills/tomlctl/references/plan.md"
summary = "plan.md's contents list and intro, and SKILL.md's plan-engine.md line, do not yet name plan next"
why = "Neither file is this task's; the leaf is documented in plan-engine.md"

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml --all-targets"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check (leaf files; stdin for plan/mod.rs and tests/it.rs)"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-tests=fail -E 'test(/^plan_next::/)'"
result = "not-run"
```

## What changed

- `tomlctl/src/plan/next.rs` (new): the `plan next` leaf. It prints `{stage, next, settle, milestone, step, round}`. `stage` and `next` come from `plan stage`. On an approved plan it builds `settle` (open runs other than elaborate/cold-read with run_id, step and session; unstamped rows of other milestones; parked rows; unapplied requests; failed rows), picks the milestone (a committed milestone still needing reconcile, else schedule's pick, else the first unstamped one) and names the step by the first rule of the design table that holds. It reads review stores only when the linked file exists: `reproduce_state` for reproduce/settle, and the review facade's report projection for reconcile. It prints no reference path.
- `tomlctl/src/plan/stage.rs`: `run` now prints `standing(slug, integrity)`, which returns the object, so `plan next` reuses it. `is_milestone_scoped` is `pub(super)`. Output is unchanged.
- `tomlctl/src/cli/types/plan.rs`: `PlanOp::Next(PlanNextArgs)` with `--slug` and the read bundle. `dispatch.rs` and `mod.rs` wire it in.
- `tomlctl/tests/plan_next.rs` (new, registered in `tests/it.rs`): 15 `plan_next::` tests covering each case the detail lists, plus fix rows of the next round giving gate.
- `tomlctl/tests/output_options.rs`: the leaf's `read` case on the draft fixture, keyed on `stage`.
- `claude/skills/tomlctl/references/plan-engine.md`: intro, contents entry and a `plan next` section with the output keys, the step rules (step names include `gate-fix`, for the C4 contract check) and the definitions the rules use.

The accept check is `Run by: gate`, so I did not run it. The new tests compile under clippy `--all-targets`, but none of them has run yet. Which capability names get registered is left to the milestone's last task.
