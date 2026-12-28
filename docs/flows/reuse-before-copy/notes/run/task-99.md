Status: done — `plan milestone drop` reopens the backlog items its removed rows had claimed, and warns when it cannot

```toml run-note
files_touched = [
  "claude/skills/tomlctl/references/plan-milestone.md",
  "tomlctl/src/backlog/triage.rs",
  "tomlctl/src/plan/drop.rs",
  "tomlctl/tests/plan_milestone.rs",
]

[[deviations]]
what = "the drop calls a new `release_claims`, which shares one body with `triage_value`, instead of calling `triage_value` itself"
why = "`triage_value` checks only the status, so an item promoted to another flow would have been reopened; checking `promoted_to` in a separate read first would leave a gap between the check and the write"
means = "call tomlctl/src/backlog/triage.rs::triage_value"

[[deviations]]
what = "a warning's `ids` are narrowed to the items this flow still claims when the backlog can be read, and are every item the drop meant to reopen when it cannot"
why = "naming an item that another flow claims would invite reopening it by hand"
means = ""

[[provides]]
symbol = "backlog::triage::release_claims"
path = "tomlctl/src/backlog/triage.rs"
use = "reopen those of some backlog items that a given flow claims, under one lock"
changed = ""

[[provides]]
symbol = "backlog::triage::claimed_by"
path = "tomlctl/src/backlog/triage.rs"
use = "which of some backlog items a given flow claims, or all of them when the backlog cannot be read"
changed = ""

[[provides]]
symbol = "plan milestone drop"
path = "tomlctl/src/plan/drop.rs"
use = "take a milestone out of the flow and hand its backlog items back"
changed = "it now writes the backlog too, and prints `reopened` and `warnings`"

[[reuse]]
need = "reopen backlog items on a condition"
found = "tomlctl/src/backlog/triage.rs triage_value and filter_on_status"
did = "extended"

[[reuse]]
need = "the shape of a warning beside a status already written"
found = "tomlctl/src/plan/close.rs backlog_warnings"
did = "followed"

[[reuse]]
need = "the items no remaining row closes"
found = "tomlctl/src/tasks/schema.rs Store::links_for"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 99"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^backlog::triage::/) | test(/^plan_milestone::.*drop/)'"
result = "pass"
```

## What changed

- `tomlctl/src/plan/drop.rs`: after the task store is written, the items the removed rows were to close, less those a remaining row still closes, are reopened with the drop's `--reason` as rationale. With nothing to hand back, or no backlog, no backlog is touched or created. A backlog failure becomes one `{kind: "backlog", ids, reason}` entry under `warnings`, and the call exits 0.
- `tomlctl/src/backlog/triage.rs`: the condition a guarded triage checks may now name any fields, not only the status. `triage_value` and the `--ndjson` form keep their behaviour and output. `release_claims` uses it to require both `promoted` and this flow in `promoted_to`.
- `tomlctl/tests/plan_milestone.rs`: the three accept tests, and the existing drop test's exact output with the two new keys. A unit test in `triage.rs` covers the item promoted to another flow.
- `claude/skills/tomlctl/references/plan-milestone.md`: the drop section says what is reopened, what stays, and what `reopened` and `warnings` hold.

When the backlog is still in the old format, the reopening write converts it and backs it up as any backlog write does; the drop does not print the `converted` report that `backlog triage` prints.

The first task check reported the lint as noise: `tomlctl/src/capabilities.rs`, held by another row, did not compile at that moment. The second call passed every check.
