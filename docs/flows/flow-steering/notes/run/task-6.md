Status: done — `backlog triage` and the library facade can take and park an item, singly or in a batch

```toml run-note
files_touched = [
    "tomlctl/src/backlog/triage.rs",
    "tomlctl/src/backlog/next.rs",
    "tomlctl/src/backlog/schema.rs",
    "tomlctl/src/cli/types/backlog.rs",
    "tomlctl/src/ledgers.rs",
    "tomlctl/src/lib.rs",
    "tomlctl/src/convert.rs",
    "claude/skills/tomlctl/references/write.md",
    "tomlctl/tests/backlog_queue.rs",
    "tomlctl/tests/backlog_write.rs",
    "tomlctl/tests/library_facade.rs",
]

[[deviations]]
what = "`next --fill` reads \"unsorted\" as a row with no `need`, whatever its `kind`."
why = "The conversion counts a row as unsorted when its kind is `unsorted` or its need is absent. Taking that wording here would offer an `unsorted`-kind row that needs a decision, which the accept check rules out."
means = "\"--fill adds only ready or unsorted ones\" in the task detail"

[[deviations]]
what = "A queued row that needs a decision or investigation is still offered by `next`; only `waiting` is skipped there."
why = "The detail limits the need filter to `--fill`, and a queued row was put there on purpose. A skipped waiting row still counts in the `position` of the rows below it, as a promoted row already does."
means = "\"next skips waiting rows\" in the task detail"

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 6"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast -E 'test(/^backlog_write::triage_/) or test(/^backlog_queue::/) or test(/^library_facade::/) or test(/^backlog::(triage|next|schema)::/) or test(=convert::tests::backlog_date_keys_coerce) or test(/date_key/)'"
result = "pass"
```

## What changed

- `triage.rs`: `Take` and `Park` transitions, in the flag form, the `--ndjson` rows (`take = true`, `park = "<reason>"`) and `BacklogTriage`. Take opens the row, sets `need` to `ready`, drops `waits_on` and stamps `taken`; park stamps `parked` and keeps the reason. Take is refused unless the row is open or parked, and park unless it is open. The refusal names the item, its status and `--reopen`, and fails the whole call, so nothing is written.
- `cli/types/backlog.rs`: `--take` and `--park`, both in conflict with `--ndjson`, and the help text for the companions, `next` and `compact`.
- `next.rs`: waiting rows are never offered, and `--fill` adds only rows that are `ready` or have no `need`.
- `ledgers.rs`: a restore may set status `parked`, and may write `need` and `waits_on`.
- `schema.rs`, `lib.rs`: the row kinds are public, exported as `BACKLOG_KINDS`.
- `convert.rs`, `write.md`: `parked` and `taken` are date keys.

`compact.rs`, `focus.rs` and `backlog/dispatch.rs` needed no edit here: compaction already leaves a parked row in place, the queue already holds live rows only, and the dispatcher passes the mode flags on whole.

The facade restore does not validate its result, as before, so a consumer undoing a take must put back `need` and `waits_on` together.

The first task check failed on one new test, whose fixture captured the same item twice. The fixture was corrected and the second call passed. The narrow run covered 122 tests.

The backlog reference pages do not describe the new flags yet; a later task of the plan updates them.
