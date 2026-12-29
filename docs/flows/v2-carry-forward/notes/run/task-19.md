Status: done — a small review of one milestone takes its targets from tomlctl and never counts as the review of the plan

```toml run-note
files_touched = [
  "tomlctl/src/review/recheck.rs",
  "tomlctl/src/review/runs.rs",
  "tomlctl/src/review/store.rs",
  "tomlctl/src/review/fields.rs",
  "tomlctl/src/review/stats.rs",
  "tomlctl/src/review/mod.rs",
  "tomlctl/src/plan/target.rs",
  "tomlctl/src/plan/view.rs",
  "tomlctl/src/plan/store.rs",
  "tomlctl/tests/review_plan_records.rs",
  "tomlctl/tests/review_runs.rs",
  "claude/skills/tomlctl/references/review.md",
  "claude/skills/tomlctl/references/review-runs.md",
  "claude/skills/tomlctl/references/plan-engine.md",
  "claude/skills/tomlctl/references/plan.md",
]

[[deviations]]
what = "The rule that the changes since review hold only covered records applies only once a run on one milestone has finished"
why = "The detail states it for any flow where no finished run digested the whole plan. A store whose whole review predates the digest and whose re-check has one would then change its answer, which the constraint on runs with `rechecks` forbids"
means = ""

[[provides]]
symbol = "plan::target::milestone_digest"
path = "tomlctl/src/plan/target.rs"
use = "the digest of the records tied to one milestone; its keys are the targets of a small review"
changed = ""

[[provides]]
symbol = "plan::target::review_delta"
path = "tomlctl/src/plan/target.rs"
use = "the plan records changed since the finished runs that covered them"
changed = "takes each digest with what its run covered; beside a run on one milestone, and with no whole digest, a record no run covered is left out"

[[provides]]
symbol = "plan::view::decision_reach"
path = "tomlctl/src/plan/view.rs"
use = "how a decision reaches a task row"
changed = ""

[[provides]]
symbol = "review::PlanCover"
path = "tomlctl/src/review/store.rs"
use = "whether a plan-family run covered the whole plan, a re-check or one milestone"
changed = ""

[[provides]]
symbol = "review::store::Run::text"
path = "tomlctl/src/review/store.rs"
use = "a non-empty string field of a stored run"
changed = ""

[[provides]]
symbol = "Unsettled::NoFinishedRun"
path = "tomlctl/src/plan/store.rs"
use = "the refusal of `plan approve --review ran` with no review of the plan"
changed = "the message adds that a run on one milestone does not count"

[[reuse]]
need = "the digest of the records of one milestone"
found = "tomlctl/src/plan/target.rs digest_of"
did = "called"

[[reuse]]
need = "which decisions bind a milestone's rows"
found = "tomlctl/src/plan/view.rs decision_reach"
did = "extended"

[[reuse]]
need = "refuse a milestone the store does not hold"
found = "tomlctl/src/plan/milestone.rs milestone_index"
did = "called"

[[reuse]]
need = "read a string field of a stored run"
found = "stats.rs rechecked and a closure in runs.rs list, both replaced by Run::text"
did = "extended"

[[reuse]]
need = "changes since review that leave out what no run covered"
found = "tomlctl/src/plan/target.rs review_delta"
did = "extended"

[[tangential]]
kind = "defect"
area = "tomlctl/src/plan/store.rs"
summary = "In a flow never reviewed, a run started with `rechecks` naming a finished run on one milestone counts as a review of the plan in plan_review_state"
why = "`plan approve --review ran` would then pass though nobody reviewed the whole plan"
proposal = "Either refuse `rechecks` on such a run while no whole review finished, or leave the re-check out of finished_runs; the constraint that runs with `rechecks` count as now kept it out of this task"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 19"
result = "pass"

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml --lib --locked"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/targets_of_one_milestone|recheck_milestone|one_milestone|^plan::target::|^review::|recheck|plan_family|run_list|^plan::store::/)' --no-fail-fast"
result = "pass"
```

## What changed

- `review/recheck.rs`: `--milestone <id>` beside `--run`, exactly one of them, refused with `--scope`. It prints `{milestone, targets}` from the plan alone.
- `plan/target.rs`: `milestone_digest` keeps the part of the plan's digest tied to the milestone. The brief is left out. `review_delta` knows what each run covered.
- `review/runs.rs`: `run start` takes `recheck_milestone` and digests through the same function. An empty id is refused as an unknown milestone, so it cannot start a whole-plan run by accident. `run list` prints the field.
- `review/store.rs`, `fields.rs`, `stats.rs`: the field, `PlanCover` and `Run::text`. `stats --plan-outcomes` prints the field beside `rechecks`.
- `plan/store.rs`: a finished run on one milestone is left out of the runs that count as a review; an unfinished one still blocks.
- The reference pages describe the flag, the field and the changed `review_delta`. `review-runs.md` says that a reader telling whether the plan's one re-check is spent leaves out rows with `recheck_milestone`.

The nextest run by hand passed 234 tests.

## Request

Q3 asked for two paths, both granted: `tomlctl/src/review/mod.rs` for the verb's help line and the `PlanCover` export, and `claude/skills/tomlctl/references/plan.md` for the condition of `--review ran`.
