Status: done — `plan checkpoint` prints `direction`: when the direction of the work left was agreed, and what changed since

```toml run-note
files_touched = [
    "tomlctl/src/plan/checkpoint.rs",
    "tomlctl/src/plan/stage.rs",
    "tomlctl/src/backlog/mod.rs",
    "tomlctl/src/backlog/query.rs",
    "tomlctl/tests/plan_checkpoint.rs",
    "claude/skills/tomlctl/references/plan-next.md",
    "claude/skills/tomlctl/references/plan-store.md",
]

[[deviations]]
what = "a row moved out of a milestone left is listed for it with `how` = `removed`, beside the additions, removals and moves into it the detail names"
why = "the milestone lost the work either way; leaving it out would hide a change to the work left. The alternative, listing only moves in, says nothing when a row goes to a milestone already under way"
means = ""

[[deviations]]
what = "a departure is matched on the files its attempt touched as well as on its row's files"
why = "the row may have been removed since, and then only the attempt still names files"
means = ""

[[provides]]
symbol = "direction"
path = "tomlctl/src/plan/checkpoint.rs"
use = "the `direction` key of `plan checkpoint`: agreed, changed, elsewhere"
changed = ""

[[provides]]
symbol = "stage::DIRECTION_STEP"
path = "tomlctl/src/plan/stage.rs"
use = "the run step that records the user's say on the work left"
changed = ""

[[provides]]
symbol = "backlog::touches"
path = "tomlctl/src/backlog/query.rs"
use = "whether a backlog row's area or evidence is, contains or lies under a path"
changed = ""

[[provides]]
symbol = "live_items"
path = "tomlctl/src/plan/checkpoint.rs"
use = "a flow's live backlog items, optionally only those minted since a time"
changed = ""

[[provides]]
symbol = "last_finish"
path = "tomlctl/src/plan/checkpoint.rs"
use = "when the latest finished run of a chosen step finished"
changed = ""

[[reuse]]
need = "a flow's live backlog items minted since a time"
found = "tomlctl/src/plan/checkpoint.rs raised"
did = "extended"

[[reuse]]
need = "whether a trail entry changed a row's spec"
found = "tomlctl/src/plan/checkpoint.rs respecified"
did = "extended"

[[reuse]]
need = "whether a backlog item touches a file"
found = "tomlctl/src/backlog/query.rs touches"
did = "extended"

[[reuse]]
need = "whether two file entries overlap"
found = "tomlctl/src/plan/claims.rs overlaps"
did = "called"

[[reuse]]
need = "whether a trail entry added a row or milestone"
found = "tomlctl/src/plan/origin.rs add_entries"
did = "called"

[[reuse]]
need = "dropping repeats in first-seen order"
found = "tomlctl/src/convert.rs distinct"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 18"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^plan_checkpoint::/)'"
result = "pass"
```

## What changed

- `checkpoint.rs`: `direction` builds the new key. `WorkLeft` picks the milestones nothing has begun on, read off the rows. `departs` leaves out trail entries written while a milestone's own `elaborate:<id>` run was open. The parts `raised` and `respecified` shared with it are now `live_items`, `last_finish`, `changes_spec` and `written_after`, and the backlog is read once. The other keys print as before.
- `stage.rs`: `DIRECTION_STEP`. `backlog/query.rs` and `backlog/mod.rs`: `touches` is visible to the plan verbs.
- `plan-next.md` documents the key, and says the list gives facts and no recommendation. `plan-store.md` names the step `direction`, and that `plan checkpoint` reads `elaborate:<id>`.
- `plan_checkpoint.rs`: four new tests, and the empty-store test expects the new key. All 14 tests of the file pass.

## For the page that reads the key

- Goal and row entries carry `how` (`added`, `changed`, `moved`, `removed`) and `fields`. A departure's `what` is a list, one text per deviation. A row since removed has `task` null.
- A new milestone gives a `goal` entry and one `row` entry for each of its rows.
- A `brief` entry shows for any approval after the first that is later than `agreed`. When an elaboration widens the goal, the direction is agreed near its start and the plan approved again after its commit, so the next reading lists a `brief` the user already settled in that session. The planner has to recognise that one, or the page could record the direction again after the amend.
- An abandoned `elaborate:<id>` run also covers the edits made while it was open.
