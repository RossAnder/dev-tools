Status: done — one function each says whether a trail entry fell inside a run, whether it is later than a time, and which findings a milestone's rows fix

```toml run-note
files_touched = [
  "tomlctl/src/plan/lane.rs",
  "tomlctl/src/plan/checkpoint.rs",
  "tomlctl/src/tasks/schema.rs",
  "tomlctl/src/plan/next.rs",
  "tomlctl/src/review/reproduce.rs",
  "tomlctl/src/plan/gate/list.rs",
]

[[deviations]]
what = "`departs` leaves skipped elaborate runs out before it calls `written_within`"
why = "`plan run skip` writes a run with no finish, which `written_within` reads as still going, so every later change to that milestone would have dropped out of `direction`"
means = "the detail's plain call of `written_within` in place of the comparison"

[[provides]]
symbol = "lane::written_within"
path = "tomlctl/src/plan/lane.rs"
use = "whether a trail entry was written while a run was going"
changed = ""
owns = "whether a trail entry was written while a run was going"

[[provides]]
symbol = "Change::written_after"
path = "tomlctl/src/tasks/schema.rs"
use = "whether a trail entry was written later than a time; an entry with no readable time was not"
changed = ""

[[provides]]
symbol = "Store::fixed_findings"
path = "tomlctl/src/tasks/schema.rs"
use = "the findings a milestone's rows fix, by review store path, in row order, each once"
changed = ""
owns = "the findings a milestone's rows fix"

[[reuse]]
need = "whether a trail entry was written while a run was going"
found = "tomlctl/src/plan/lane.rs written_within"
did = "extended"

[[reuse]]
need = "whether a trail entry was written later than a time"
found = "tomlctl/src/plan/checkpoint.rs written_after"
did = "extended"

[[reuse]]
need = "the findings a milestone's rows fix"
found = "tomlctl/src/plan/next.rs fixed_findings"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 63"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast -E 'test(/^(plan_checkpoint|plan_next|review_reproduce)::/) or test(/fixed_findings_follow|an_entry_is_later|only_an_elaboration/) or test(/plan::(lane|next|checkpoint|gate::list)::/)'"
result = "pass"
```

## What changed

- `plan/lane.rs`: `written_within` is visible to its sibling modules and says how it reads a run with no finish or no start.
- `plan/checkpoint.rs`: `departs` calls `written_within`; its own `written_after` is gone and its users call the method. A new test covers an elaboration that ran, another milestone's, and a skipped one.
- `tasks/schema.rs`: `Change::written_after` and `Store::fixed_findings`, each with a test.
- `plan/next.rs`: `added_after` and the reproduce step read the two methods; the local `fixed_findings` is gone.
- `review/reproduce.rs`: `milestone_fixes` takes its own store's entry of `fixed_findings`, still in row order.
- `plan/gate/list.rs`: the base arm of `fix_rows` held a third copy of the later-than test and calls `written_after` now. Request Q4 asked for this file as a reuse item, and it was granted.

## What a present user sees

Nothing changes for any store that tomlctl's verbs wrote. `plan checkpoint` differs only on two kinds of damaged elaborate run, which only an edit by hand can leave:

- one whose start names no instant used to count as going from the beginning, and now counts as never going, as the task's detail says;
- one closed by an outcome with no readable finish used to count as never going, and now counts as still going.

`plan next` takes the findings in row order where it took them in link order; it only tests them, so its answer is the same.

## Checks

The first task check reported its lint as noise: `review/store.rs`, which another task holds, did not compile at that moment. The second call passed all 11 checks. The narrow run passed its 103 tests.
