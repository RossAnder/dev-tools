Status: done — a finder's assignment on a flow's store carries flow_base, the parent of the flow's oldest stamped commit

```toml run-note
files_touched = [
  "tomlctl/src/review/bounds.rs",
  "tomlctl/src/review/query.rs",
  "tomlctl/tests/review_query.rs",
  "claude/skills/tomlctl/references/review-runs.md",
]

[[tangential]]
kind = "debt"
area = "claude/skills/tomlctl/references/review-runs.md"
summary = "The --flow-bounds paragraph lists the flow's own records without .claude/owners.toml"
why = "shared_record in tomlctl/src/review/bounds.rs now counts the owner store as a flow record, so the listed set is one short"
proposal = "Add `.claude/owners.toml` to the parenthesised list after `.claude/inputs.toml`"

[[tangential]]
kind = "debt"
area = "claude/skills/tomlctl/references/review.md"
summary = "The finder row of the role projection table does not name flow_base"
why = "It lists the other keys of a cell's assignment, so a reader of that table alone would not learn of the new one"
proposal = "Add flow_base to the row, pointing at the Bounds section of review-runs.md"

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 7"
result = "pass"
```

## What changed

- `tomlctl/src/review/bounds.rs`: `flow_base` returns the first parent of the flow's oldest stamp, or
  nothing where `compute` would refuse the stamps. The steps it shares with `compute` (resolving and
  ordering the stamps, taking the oldest one's parent) moved into `oldest_first` and `first_parent`;
  `compute` keeps its refusals and their messages. The `shared_record` change in the same file's diff
  was there before this task.
- `tomlctl/src/review/query.rs`: the finder assignment of every cell but the context-free one gains
  `flow_base` on a flow's store. It is computed at each read and never stored. As the detail says
  "every cell", perf and plan runs on a flow's store carry it too.
- `tomlctl/tests/review_query.rs`: `flow_base_is_where_the_flow_began_on_an_unreviewed_run` starts a
  real `--unreviewed` run after a finished one, and checks that the context-free cell has no
  `flow_base`. `flow_base_is_absent_without_one_start` covers no stamp, an oldest stamp with no
  parent, two ancestry lines, an unknown stamp, no task store and a flow-less store.
- `claude/skills/tomlctl/references/review-runs.md`: the Bounds section documents the key and when it
  is absent.

The first task check also exited 0, but reported its two cargo test checks as noise: the crate did not
compile over a sibling's in-flight `owners` edit. A second call, once that edit was in place, passed
all seven checks, the new tests among them.
