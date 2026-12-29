Status: done — the runs a review delta is measured against, the unverified read and the milestone target text each have one version

```toml run-note
files_touched = [
  "tomlctl/src/cli/types/shared.rs",
  "tomlctl/src/review/store.rs",
  "tomlctl/src/review/runs.rs",
  "tomlctl/src/review/tier.rs",
  "tomlctl/src/review/facade.rs",
  "tomlctl/src/review/bounds.rs",
  "tomlctl/src/plan/store.rs",
  "tomlctl/src/plan/target.rs",
  "tomlctl/src/plan/progress.rs",
  "tomlctl/src/tasks/backlog_refs.rs",
]

[[provides]]
symbol = "review::store::Store::digested_plan_runs"
path = "tomlctl/src/review/store.rs"
use = "the finished plan-family runs that recorded a digest, oldest first, each with its cover"
changed = ""
owns = "which plan runs the review delta is measured against"

[[provides]]
symbol = "review::store::PlanFamily::digested"
path = "tomlctl/src/review/store.rs"
use = "the same runs, for a reader outside the review module"
changed = "PlanRun no longer carries plan_digest"

[[provides]]
symbol = "ReadIntegrityArgs::unverified"
path = "tomlctl/src/cli/types/shared.rs"
use = "read flags with both checks off, for a read no command line passed the flags to"
changed = ""
owns = "the read and write integrity flags"

[[provides]]
symbol = "plan::target::review_delta"
path = "tomlctl/src/plan/target.rs"
use = "the plan records changed since the finished runs that covered them"
changed = "it and removed_surfaces take the digests owned, not as references"

[[reuse]]
need = "the runs a review delta is measured against"
found = "tomlctl/src/review/runs.rs start_digest"
did = "extended"

[[reuse]]
need = "read flags with both checks off"
found = "tomlctl/src/review/runs.rs unverified_read, tomlctl/src/review/tier.rs integrity"
did = "extended"

[[reuse]]
need = "take a milestone target apart"
found = "tomlctl/src/plan/target.rs parse"
did = "called"

[[tangential]]
kind = "debt"
area = "tomlctl/src/lib.rs"
summary = "The task snapshot read in tomlctl/src/lib.rs (line 113) and the one in tomlctl/src/plan/lane.rs (line 77) still write the read flags with both checks off by hand"
why = "ReadIntegrityArgs::unverified now holds that value"
proposal = "Call ReadIntegrityArgs::unverified in both"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 62"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --lib --test it -E 'test(the_delta_compares_each_target) + test(/plan_family/) + test(a_finished_run_on_one_milestone) + test(removing_a_last_surface) + test(/^review_runs::.*(delta|digest)/)'"
result = "pass"
```

## What changed

No command prints anything different.

- `review/store.rs`: `Store::digested_plan_runs` holds the rule, taken from `start_digest`. `plan_family` hands
  its result on as `PlanFamily::digested`, and `PlanRun.plan_digest`, left without a reader, is gone.
- `review/runs.rs`: `start_digest` calls the method. `unverified_read` is gone.
- `plan/store.rs`: `plan_review_state` passes `family.digested` straight to `review_delta`. How it fills
  `finished_runs` and `unfinished_runs` is unchanged.
- `plan/target.rs`: `review_delta` and `removed_surfaces` take owned digests, so that both callers pass the
  method's result as it is. The cost is one clone of each finished digest at a run start. `removed_surfaces`
  reads the milestone id through `parse`. For a key `parse` refuses, such as one with a padded milestone id, it
  finds no surfaces; the milestone verbs trim ids, so no key they lead to is affected.
- `cli/types/shared.rs`: the constructor `ReadIntegrityArgs::unverified`. The shipped literals in the task's
  files use it, and `integrity` in `review/tier.rs` is gone. Literals in test code were left, as the task says.

The unit test of the delta builds owned digests through a small closure; its cases and expected values are the
same. The plan family test also asserts that runs without a digest give an empty `digested`. The hand-run command
passed 11 tests, the integration test of a removed last surface among them.

The literal in `lib.rs` was not requested: the task limits the change to the files it holds.
