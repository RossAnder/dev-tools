Status: done — `backlog add` folds onto the live row, refuses badly shaped payload fields and dangling relation ids, and gives non-ASCII summaries their own fingerprints

```toml run-note
files_touched = ["tomlctl/src/backlog/ids.rs", "tomlctl/src/backlog/add.rs", "tomlctl/tests/backlog_convert.rs"]

[[deviations]]
what = "A payload date field also refuses a bare time such as `10:00:00`, which parses as a TOML `Datetime`."
why = "The finding asks for a date or datetime; a bare time names no day, so `compact` could not age the row by it."
means = "refuse any value that is not a string parsing as a TOML date or datetime"

[[tangential]]
kind = "debt"
area = "claude/skills/tomlctl/references/backlog.md"
summary = "The `backlog add --json` reference does not say that a value of the wrong type, or a `related`, `duplicate_of` or `supersedes` id that does not exist, is refused"
why = "A caller staging an `add-many` batch learns these rules only from the error"
proposal = "Extend the `--json` row of the `backlog add` flag table with one sentence naming both refusals and their kinds, `validation` and `not_found`"

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 41"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast -E 'test(/^backlog::(add|ids|check|convert|edit|seen)/) + test(/^backlog_convert::/)'"
result = "pass"
```

## What changed

`tomlctl/src/backlog/ids.rs`

- `fingerprint` hashes the trimmed raw summary when `normalise` leaves nothing of it. Every other digest, and that of an empty summary, is unchanged; the pinned digests still hold. A row already stored under the empty form keeps its old fingerprint, so a later capture of the same wholly non-ASCII wording mints a new row once. That follows the finding's instruction to add no migration.
- `position_to_fold` picks the first live row holding a fingerprint, else the first of any status. `position_of` is unchanged and still serves `know_wording` and the compacted lookup.

`tomlctl/src/backlog/add.rs`

- `add_item` uses `position_to_fold`, so bump, skip and fail all name the live row.
- `string_of` and `strings_of` return a `Result`: `null` is absent, and any other wrong type is refused with `kind=validation`, naming the field. An empty string in `tags`, `evidence` or `related` is refused as a non-array.
- `payload_value` enforces text, list and date shapes. `null` and the empty string stay absent there.
- `resolve_related` checks `duplicate_of` and `supersedes` as it checks `related`, before any mutation.
- Tests cover each wrong shape, null fields and absent relation ids. The identity test now seeds the row its `duplicate_of` names.

`tomlctl/tests/backlog_convert.rs`

- A converted store with a dismissed row ahead of an open one under the same wording: `add` bumps the open one and leaves the dismissed one alone.

The narrow test run passed 113 tests, with other workers' edits to the backlog module in the tree. The milestone's reproduce check is the gate's to run.
