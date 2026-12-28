Status: done — one list of a handover's keys feeds `plan handover set`, review targets and the plan digest

```toml run-note
files_touched = [
  "claude/skills/review-method/references/plan-records.md",
  "tomlctl/src/plan/records.rs",
  "tomlctl/src/plan/target.rs",
  "tomlctl/tests/plan_records.rs",
]

[[deviations]]
what = "A review edit of a handover's `blocks` is refused when it names a task the store does not hold"
why = "The finding says the edit path handles the added keys already, but it wrote `blocks` without the task check `plan handover set` makes, so making the key a target would have let a review store an unknown task"
means = "the finding's fix, which names no change to the edit path"

[[provides]]
symbol = "plan::records::review_keys"
path = "tomlctl/src/plan/records.rs"
use = "the keys of a decision, contract or handover a review finding may target, and the digest covers"
changed = "a handover also gives `blocks` and `ready_check`; it returns a Vec, derived from the settable keys"

[[provides]]
symbol = "plan::records::apply_review_edit, validate_review_edit"
path = "tomlctl/src/plan/records.rs"
use = "apply or try one review edit to a plan record"
changed = "a handover's `blocks` and `ready_check` can be edited, and a `blocks` naming an unknown task is refused"

[[reuse]]
need = "the list of a handover's keys"
found = "tomlctl/src/plan/records.rs HANDOVER_SET_KEYS"
did = "called"

[[reuse]]
need = "refuse a `blocks` naming an unknown task"
found = "tomlctl/src/plan/records.rs upsert_handover, inline check"
did = "extended"

[[reuse]]
need = "read the flow's task store"
found = "tomlctl/src/plan/store.rs load_tasks"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 90"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^plan_records::a_(review_edit|handover)/) + test(/plan::target::tests::/) + test(/plan::records::tests::/) + test(an_accepted_handover_edit_is_written) + test(every_target_kind_is_accepted)' --no-fail-fast"
result = "pass"
```

## What changed

- `tomlctl/src/plan/records.rs`: the second list, `HANDOVER_KEYS`, is gone. `review_keys` derives a
  handover's keys from `HANDOVER_SET_KEYS`, less `id` and `note`, plus `done`. `record_edit` reads the
  same function, so its accepted keys and its refusal message follow it. `note` stays out by name, since
  it records what was observed after the review. The unknown-task check on `blocks` moved into
  `check_blocks`, which `plan handover set` and a review edit both call.
- `tomlctl/src/plan/target.rs`: takes the derived list; the digest test also expects
  `handover:H1.blocks` and `handover:H1.ready_check`.
- `tomlctl/tests/plan_records.rs`: a review edit sets `blocks` through `review apply`, and one naming an
  unknown task is refused with nothing written.
- `claude/skills/review-method/references/plan-records.md`: the `handover:H<n>` row lists the two keys.

The test the accept check names walks `HANDOVER_SET_KEYS` itself, so a key added there must also parse as
a target and have a value to digest.

A flow whose review finished before this shows `blocks` and `ready_check` of each handover once in its
review delta, as the finding says.

The first task check reported the lint and both test checks as `noise`: files another task holds did not
compile at that moment. A second call, once they did, passed all six checks. The accept check on findings
that no longer reproduce is the gate's and was not run here.
