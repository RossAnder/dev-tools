Status: done — all ten findings are fixed: the milestone trail key and field have one home, `direction` reports dropped and emptied milestones, and the repeated tests are gone

```toml run-note
files_touched = [
  "tomlctl/src/plan/checkpoint.rs",
  "tomlctl/src/plan/lane.rs",
  "tomlctl/src/plan/milestone.rs",
  "tomlctl/src/review/target.rs",
  "tomlctl/src/tasks/schema.rs",
  "tomlctl/src/tasks/remove.rs",
  "claude/skills/tomlctl/references/plan-next.md",
  "claude/skills/tomlctl/references/plan-probes.md",
  "tomlctl/tests/plan_checkpoint.rs",
  "tomlctl/tests/plan_check.rs",
]

[[provides]]
symbol = "tasks::schema::milestone_ref"
path = "tomlctl/src/tasks/schema.rs"
use = "the `[[changes]]` key of a milestone, from its id"
changed = ""

[[provides]]
symbol = "tasks::schema::MILESTONE_FIELD"
path = "tomlctl/src/tasks/schema.rs"
use = "the trail field of a row that changed milestone or was removed"
changed = ""

[[provides]]
symbol = "plan::checkpoint::row_changes"
path = "tomlctl/src/plan/checkpoint.rs"
use = "what became of each row since a time, as the given milestones see it"
changed = "takes the milestones as a slice instead of the whole `WorkLeft`"

[[reuse]]
need = "the trail key of a milestone"
found = "tomlctl/src/plan/lane.rs milestone_ref"
did = "extended"

[[reuse]]
need = "whether the rows an agreed milestone held were taken out"
found = "tomlctl/src/plan/checkpoint.rs row_changes"
did = "extended"

[[reuse]]
need = "whether a milestone is dropped and holds no row"
found = "tomlctl/src/tasks/schema.rs Store::finished_by_drop"
did = "called"

[[tangential]]
kind = "debt"
area = "tomlctl/src/review/survey.rs"
summary = "clippy warns of a needless borrow at tomlctl/src/review/survey.rs:1134, `is_some_and(&selects)`"
why = "it is the one warning in the library, so a new one is easier to miss beside it"
proposal = "pass `selects` without the borrow, as clippy suggests"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 68"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^plan_checkpoint::/) + test(/^plan_check::/) + test(/plan::checkpoint::tests/) + test(/plan::lane::tests/)'"
result = "pass"
```

## What changed

- `tomlctl/src/tasks/schema.rs` holds `milestone_ref` and `MILESTONE_FIELD`. `checkpoint.rs`, `lane.rs`, `milestone.rs`, `review/target.rs` and `tasks/remove.rs` use them, and the private copies are gone. No user of the module sees a different value.
- `tomlctl/src/plan/checkpoint.rs`:
  - `direction` adds a `goal` entry with `how` `dropped` or `emptied` for an agreed milestone whose work is gone, after the other `goal` entries. A milestone counts as emptied when `row_changes` finds a row it held at the agreed time taken out since, so a row gained and lost since does not count, nor does one its own elaboration took out.
  - A drop made while the milestone's own elaboration was open is left out too, by the same `departs` rule.
  - `departs` counts only finished and open elaborations, so an abandoned one hides nothing.
  - The test for a milestone a checkpoint's pass added, now needed in three places, is one function, `added_by_a_pass`.
- `plan-next.md` and `plan-probes.md` say what the findings asked: the two new `how` values, that an abandoned run hides none, and what the digest leaves out.
- `tomlctl/tests/plan_checkpoint.rs`: one new test covers a dropped and an emptied milestone, and as no entry one added and dropped since, one whose only row was added and removed since, one emptied by its own elaboration, and one of a pass.
- `tomlctl/tests/plan_check.rs`: the six repeated tests are deleted and the kept approval test is renamed to name both classes.

The hand-run tests were 173, all passing.
