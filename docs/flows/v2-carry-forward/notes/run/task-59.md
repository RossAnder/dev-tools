Status: done — the reproduce check covers the defects a milestone fixes, and never its cleanups

```toml run-note
files_touched = [
  "tomlctl/src/review/store.rs",
  "tomlctl/src/review/reproduce.rs",
  "tomlctl/src/review/schedule.rs",
  "tomlctl/src/plan/emit.rs",
  "tomlctl/src/plan/next.rs",
  "tomlctl/tests/plan_emit.rs",
  "tomlctl/tests/plan_next.rs",
  "tomlctl/tests/review_reproduce.rs",
  "tomlctl/tests/review_schedule.rs",
  "claude/skills/tomlctl/references/plan-engine.md",
  "claude/skills/tomlctl/references/plan-next.md",
  "claude/skills/tomlctl/references/review-apply.md",
  "tomlctl/README.md",
]

[[provides]]
symbol = "review::store::Finding::is_reproduced"
path = "tomlctl/src/review/store.rs"
use = "whether a milestone's reproduce check covers a finding: it is a defect"
changed = ""

[[provides]]
symbol = "review::store::reproduce_state"
path = "tomlctl/src/review/store.rs"
use = "what a reproduce launch reads from a review store for one flow's milestone"
changed = "`covered`, finding id to whether it is reproduced, takes the place of `checkable`"

[[provides]]
symbol = "plan emit reproduce-units"
path = "tomlctl/src/plan/emit.rs"
use = "the reproduce check's launches of a milestone"
changed = "units hold defects alone and carry no `route`; a store with no defect gives no launch and adds no suffix to the other's run_dir"

[[provides]]
symbol = "review reproduce-status --flow --milestone"
path = "tomlctl/src/review/reproduce.rs"
use = "whether every defect a milestone fixes has the expected verdict"
changed = "cleanups are neither listed nor required, and a milestone that fixes cleanups alone passes with an empty list"

[[provides]]
symbol = "plan next"
path = "tomlctl/src/plan/next.rs"
use = "where a run stands"
changed = "a milestone that fixes cleanups alone owes no `reproduce` or `settle` step"

[[reuse]]
need = "one rule for whether a finding is reproduced"
found = "tomlctl/src/review/store.rs Finding::checker_settles and reproduce_state"
did = "extended"

[[tangential]]
kind = "debt"
area = "tomlctl/src/cli/types/plan.rs"
summary = "The `--milestone` help of `plan emit reproduce-units` says `The milestone whose fixed findings are checked`; only its defects are checked."
why = "The help text is wider than what the verb does."
proposal = "Say `fixed defects` in the help of PlanEmitReproduceUnitsArgs."

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 59"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast -E 'test(/^plan_emit::reproduce_units/) | test(/^plan_next::/) | test(/^review_reproduce::/) | test(/^review_schedule::/) | test(reproduce_state_takes)'"
result = "pass"
```

## What changed

- `review/store.rs`: `Finding::is_reproduced` replaces `checker_settles`, and `ReproduceState` holds its answer per finding.
- `review/reproduce.rs`: a milestone selection skips cleanups after checking that every linked id exists. No link to the store still fails, and ids given by hand are all checked. The help of `--flow` and `--milestone` says defects.
- `review/schedule.rs`: the check's words are "every defect this milestone fixes no longer reproduces".
- `plan/emit.rs`: units are cut down to their defects before the launches are built, and the route is gone. Because the links of every row are now read first, `--relaunch` also refuses an id missing from the store when it is on a row `--task` does not name; the first launch would have refused it already.
- `plan/next.rs`: the `reproduce` and `settle` rules read the defects alone. A linked finding its store does not hold still counts as a defect, so the step stays owed and the emit names the stale link instead of the gate finding it later.
- Tests: the fixtures of `plan_emit.rs` and `plan_next.rs` are defects by default, the test of the two routes is replaced by one on cleanups, and each reader has cases with cleanups alone and cleanups beside a defect. The hand-run set passed, 103 tests.
- References and README: the matching rows and paragraphs.

`apply-rows.md` still describes the routes and the old check text; the plan gives that page to a later task. Verdicts stored `by = "checker"` are still read, and `review reproduce` still accepts them.
