Status: done — `backlog relate` refuses a duplicates or supersedes link whose surviving item leads back, through dismissed items, to the one it dismisses

```toml run-note
files_touched = ["tomlctl/src/backlog/relate.rs", "tomlctl/tests/backlog_edit.rs", "claude/skills/tomlctl/references/backlog.md"]

[[deviations]]
what = "every stand-in of a dismissed item is followed, and a live one on any branch allows the link even when another branch reaches the item being dismissed"
why = "an item can hold its own duplicate_of and also be named by several supersedes fields; following only one would refuse or allow by store order. With a live stand-in the problem still has a live item, so refusing would be wrong"
means = "the detail, which describes one stand-in per item"

[[deviations]]
what = "the edits were applied with a one-off Python replace script instead of the Edit tool"
why = "a slip against the worker's file-edit rule, not something the code required; the diff was checked afterwards and holds only the intended hunks, with no carriage returns or whitespace errors"
means = "the Edit and Write tools"

[[tangential]]
kind = "debt"
area = "tomlctl/src/backlog/edit.rs"
summary = "the test module imports FIELD_PROBLEM and never uses it"
why = "every test build of the crate prints an unused_imports warning"
proposal = "delete the `use crate::backlog::schema::FIELD_PROBLEM;` line in the test module"

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 75"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/backlog::relate::/) + test(/^backlog_edit::.*relate|^backlog_edit::a_link/)'"
result = "pass"
```

## What changed

- `tomlctl/src/backlog/relate.rs`: `chain_back_to` walks breadth first from the surviving item, only
  out of dismissed items, along `duplicate_of` and the items whose `supersedes` names the current one.
  `refuse_conflict` calls it after the two existing two-item checks, whose messages are unchanged, and
  refuses with `kind=validation`, printing the chain as `A -> B -> C` and the `triage --reopen` to run.
  It runs before any mutation. A stored circle or an id with no row ends its branch. Two unit tests
  cover those endings and a live stand-in beside the chain.
- `tomlctl/tests/backlog_edit.rs`: `a_link_that_closes_a_circle_of_dismissed_items_is_refused` covers
  circles of three by duplicates, by supersedes and mixed, a mixed circle of four, unchanged store
  bytes on refusal, and the accepted link when an item on the way was reopened.
- `claude/skills/tomlctl/references/backlog.md`: the rule, in the `backlog relate` section.

The walk stops at the item being dismissed and does not look at that item's own stand-ins. An already
dismissed item that has a live stand-in of its own is therefore still refused when the chain reaches
it, as the outcome states.
