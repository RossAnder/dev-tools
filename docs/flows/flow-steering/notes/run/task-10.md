Status: done — a milestone stores `serves` and `support`, and the snapshot and the human and digest views show them

```toml run-note
files_touched = [
    "tomlctl/src/tasks/schema.rs",
    "tomlctl/src/plan/milestone.rs",
    "tomlctl/src/cli/types/plan.rs",
    "tomlctl/src/tasks/snapshot.rs",
    "tomlctl/src/plan/view.rs",
    "tomlctl/tests/plan_milestone.rs",
    "tomlctl/tests/tasks_snapshot.rs",
]

[[deviations]]
what = "The digest gains a top-level `milestones` list of `{id, serves, support}`, holding only milestones that record either and absent when none does"
why = "The digest listed only deferred milestones and counts, so it had no place to show a milestone that is not deferred. Listing every milestone always would have changed the digest of every existing flow"
means = "none named; the detail says only that the digest view shows both"

[[deviations]]
what = "`serves` and `support` appear in the snapshot and the digest only when recorded, not as empty values"
why = "It matches how the snapshot writes `gate_passed`, and leaves the output for a store without them unchanged"
means = "none named"

[[deviations]]
what = "`--serves` also refuses an id given twice"
why = "The other list flags on the milestone verbs (`--ui-state`, `--base-link`) refuse a repeat"
means = "none named; the detail asks only for the malformed-id refusal"

[[tangential]]
kind = "direction"
area = "tomlctl/src/plan/approve.rs"
summary = "The `deferred_milestones` list `plan approve` prints holds only `id` and `reason`, not `serves` or `support`"
why = "The same list in `plan view --for digest` now carries both, so the two differ"

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 10"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --test it -- serves_refuses_a_malformed serves_and_support_changes_are a_milestone_carries_what"
result = "pass"
```

## What changed

- `tomlctl/src/tasks/schema.rs`: `MilestoneSpec` gains `serves` (a list of ids) and `support` (a string). Each is written after the other fact keys and only when it holds a value, so a store without them keeps its bytes. The schema version is unchanged.
- `tomlctl/src/plan/milestone.rs` and `tomlctl/src/cli/types/plan.rs`: `plan milestone add` and `update` take `--serves S1,S3` and `--support '<text>'`. On `update`, giving one leaves the other, and an empty value clears it. An id that is not `S` followed by digits is refused, and nothing is written. Each change is audited on an audited store. Whether an id exists in the brief is not checked here; that is a `plan check` class.
- `tomlctl/src/tasks/snapshot.rs`: a milestone entry carries both when recorded. A milestone whose only fact is one of them now appears in the list.
- `tomlctl/src/plan/view.rs`: the human view prints `Serves` and `Support` lines under the goal. The digest has the `milestones` list described above, and its `open_items.deferred_milestones` entries carry both.
- `tomlctl/tests/plan_milestone.rs` and `tomlctl/tests/tasks_snapshot.rs`: tests for the round trip, the refusals, the audit rows and the snapshot.

The reference pages do not yet describe the new flags or the digest's `milestones` key; they are outside this task's files.

The first task check could not compile the crate's unit tests, because of an unfinished edit in `tomlctl/src/backlog/convert.rs`, which this task does not hold. It reported the dispatch tests and the accept test as noise. A second call, after that edit was finished, passed all ten checks.
