Status: done — `plan checkpoint` reports the facts an offer rests on, and an open checkpoint blocks nothing and is named by `plan next`

```toml run-note
files_touched = [
  "tomlctl/src/plan/checkpoint.rs",
  "tomlctl/src/plan/mod.rs",
  "tomlctl/src/plan/dispatch.rs",
  "tomlctl/src/plan/stage.rs",
  "tomlctl/src/plan/next.rs",
  "tomlctl/src/cli/types/plan.rs",
  "tomlctl/src/review/mod.rs",
  "tomlctl/tests/plan_checkpoint.rs",
  "tomlctl/tests/it.rs",
  "tomlctl/tests/plan_next.rs",
  "tomlctl/tests/output_options.rs",
]

[[deviations]]
what = "The output has one key the design's table lacks: `milestone`, the milestone `answered` is about"
why = "The orchestrator must name the run step `checkpoint:<id>`, and after a re-entry or a fix milestone no other key says which id that is"
means = "the design's key table"

[[deviations]]
what = "The newest committed milestone is the one whose commit is newest in git history; store order decides only between commits git cannot order"
why = "Milestones do not always run in store order, since a deferred one is passed over and fixes are stored ahead of later work. Store order alone would name the wrong milestone"
means = "the design says newest and not by what"

[[deviations]]
what = "Upstream is followed to its end: with C after B after A, A counts as upstream of C"
why = "`milestones::upstream` follows task edges to the end but an `after` only one step, so a base two `after` steps back would go unreported. The cost is that a milestone ordered late for another reason is also listed"
means = "the design says upstream and downstream only"

[[deviations]]
what = "`next` may name a deferred milestone that is already being elaborated"
why = "It is still deferred and still what comes next; leaving it out would hide that it builds on unreviewed work"
means = "the design says the first deferred milestone with nothing left to wait for"

[[deviations]]
what = "How `rough` counts: a gate round failed when its last run did not pass; failed and parked rows come from the recorded attempts; a row is respecified when its action, detail or any spec field changed after the first run that launched it"
why = "A rerun that passed within its round is not a failed round, the rows of a committed milestone all read done, and a widened file list or a new dependency is a mechanical replan rather than a new spec"
means = "the design names the counts and not their rules"

[[tangential]]
kind = "debt"
area = "tomlctl/src/plan"
summary = "`schedule.rs` and `close.rs` each still collect the milestones under elaboration by hand"
why = "`stage::elaborating` now does it for `plan next` and `plan checkpoint`; the copies can drift in what counts as an open elaboration"

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 14"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^output_options::/) + test(/^plan_next::/) + test(/^plan_stage::/) + test(/every_test_file/)'"
result = "pass"
```

## What changed

- `plan/checkpoint.rs`: the verb. It prints `milestone`, `answered`, `unreviewed`, `next`, `next_builds_on`, `base_for` (an object from each unreviewed milestone to a list), `rough` (one object per unreviewed milestone, with the row ids under `failed`, `parked` and `respecified`), `raised` (`items`, `decisions`, `questions`) and `remaining`. It takes the schedule, the covered stamps, the gate rounds and the attempts from the code and records that already hold them.
- `raised.items` starts at the newest finished checkpoint; a skipped one does not move the start. An item dated only to the day counts when it is that checkpoint's day. `raised.decisions` and `raised.questions` have no start date.
- `plan/stage.rs`: `checkpoint:<id>` is milestone-scoped, so after approval it is listed under `open_runs` and never among the blockers. `elaborating` is shared with `plan next`.
- `plan/next.rs`: a `checkpoint` key, `{milestone, step, session}` for the oldest open one, or null.
- `cli/types/plan.rs`: the verb, and the help of `plan open --from`.
- `review/mod.rs`: re-exports the review store's `resolve` and `load` for `plan checkpoint`.
- Tests: the six named checkpoint tests, the `plan next` one, and the output-options case for the verb.

## Checks

The first task check failed on two compile errors in the new module; the second exited 0 with every check passing. The hand run passed all 80 tests. The built binary was also run read-only over three of this repository's flows and answered each.

The reference pages do not describe the verb or the new `plan next` key yet.
