Status: done — every backlog verb and the library facade read and write the new rows; the first write to an old store converts it after a backup

```toml run-note
files_touched = [
    "tomlctl/src/backlog/schema.rs",
    "tomlctl/src/backlog/ids.rs",
    "tomlctl/src/backlog/convert.rs",
    "tomlctl/src/backlog/mod.rs",
    "tomlctl/src/backlog/add.rs",
    "tomlctl/src/backlog/add_many.rs",
    "tomlctl/src/backlog/edit.rs",
    "tomlctl/src/backlog/compact.rs",
    "tomlctl/src/backlog/focus.rs",
    "tomlctl/src/backlog/triage.rs",
    "tomlctl/src/backlog/relate.rs",
    "tomlctl/src/backlog/reconcile.rs",
    "tomlctl/src/ledgers.rs",
    "tomlctl/src/io.rs",
    "tomlctl/src/store_guard.rs",
    "tomlctl/tests/backlog_convert.rs",
    "tomlctl/tests/it.rs",
    "tomlctl/tests/backlog_write.rs",
    "tomlctl/tests/backlog_edit.rs",
    "tomlctl/tests/payload_toml.rs",
    "tomlctl/tests/library_facade.rs",
]

[[deviations]]
what = "The add and add-many envelopes print `fingerprint` where they printed `dedup_id`"
why = "The stored key is gone, and the old name would point at nothing on the row. Keeping the old name through the window was the alternative; it is not among the spellings the design keeps."

[[deviations]]
what = "The library facade converts and backs up but does not report `converted`"
why = "Its documented return is the applied and stale ids, and the triage and focus wrappers in lib.rs, which this task does not hold, already drop every other key. Reporting it from the tier and restore writes alone would differ between facade calls."

[[deviations]]
what = "A `relate` that changes nothing no longer writes at all"
why = "It went through the unconditional write helper, which would have converted the store, or rewritten a stale sidecar, for a call that changed no row."

[[deviations]]
what = "ledgers::read parses the owned document instead of the borrowed one"
why = "The conversion works on the owned value. A second shape test over the borrowed tree would have put knowledge of the old format outside convert.rs. An out-of-range integer still fails the read, now with the parser's own error."

[[deviations]]
what = "Git that cannot name the common directory refuses the write in a linked worktree, and falls back to `.git` itself in a main one"
why = "The design covers inside and outside a repository. Copying into `.claude/` inside a repository could put the backup in a commit."

[[deviations]]
what = "A payload or edit row carrying both `context` and `problem` is refused, as is a payload text field that is not a string"
why = "Choosing one of the two texts would drop the other silently, and a number stored in a prose field would be invisible to every reader."

[[tangential]]
kind = "debt"
area = "claude/skills/tomlctl/references/backlog.md"
summary = "The add and add-many envelope examples and the row tables still show `dedup_id` and `context`"
why = "The page describes the old row until it is rewritten; it should also name the `fingerprint` and `converted` envelope keys."

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 2"
result = "pass"

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml --all-targets"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast -E 'test(/^(backlog|ledgers|store_guard|io)::/) | test(/^(backlog_convert|backlog_write|backlog_edit|backlog_queue|backlog_reconcile|payload_toml|library_facade|layout_stamp|store_guard|flow_doctor)::/)'"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast -E 'test(/^(backlog_check_batch|backlog_read|list_grep|plan_open|plan_lifecycle)::/)'"
result = "fail"
```

## What changed

- `schema.rs`: `mutate_store` is the one write seam. It converts inside the lock, runs the caller's change, copies the original bytes aside when that change is to be persisted, and returns `created` plus the `converted` report. `read_store`, `read_for_preview` and the facade read convert in memory. `SCHEMA_VERSION` lives here. `validate` takes `parked` with its pair, `need`, `waits_on` exactly with `waiting`, and `taken` on open, promoted and resolved rows only; `focus` is refused on any row that is not live.
- `ids.rs`: `mint_id` ranks by birth fingerprint as before and widens past any id a live or compacted row holds, up to the whole fingerprint. `position_of` finds a row by any of its fingerprints.
- `convert.rs`: `back_up` writes the original bytes to a new file and never overwrites an earlier one.
- `add.rs`, `add_many.rs`, `edit.rs`: new fields are accepted in a payload through the field table; old kinds, `--context` and a `context` key land under their new spelling with an advisory. An emptied `problem` is left out or removed.
- `compact.rs`: what a compacted row keeps comes from the field table. Parked rows never fold.
- `focus.rs`, `triage.rs`, `relate.rs`, `reconcile.rs`, `ledgers.rs`: write through `mutate_store`.
- `io.rs` seeds a new backlog at version 2. `store_guard.rs` names `problem`.
- `next.rs`, `fields.rs`, `tests/backlog_queue.rs`, `tests/backlog_reconcile.rs`, `tests/layout_stamp.rs` and `tests/flow_doctor.rs` needed no edit from this task.

A copy of this repository's own store was converted in a linked worktree: 862 rows, 61 unsorted, the backup in the main worktree's git directory byte for byte the original, and the next write reported no conversion.

## Tests that fail until the reading modules switch over

The last check above runs 64 tests, of which 15 fail. A wider selection of 803 tests, taking in the other backlog, inputs, plan and dispatch tests, failed on the same 15 and no others:

- `backlog_check_batch`: 3 tests
- `backlog_read`: 5 tests
- `list_grep`: 5 tests
- `plan_open`: `from_fills_intent_background_and_a_pointer_note`
- `plan_lifecycle`: `a_plan_runs_from_open_to_drift`

`check`, `query` and `plan open` still read `dedup_id`, `context` and the old kind names, which no row carries any more, and this task's detail leaves those modules to the next one. Until that lands, `backlog check` finds no exact match, so a binary must not be installed from this tree in between.

## For the tasks that follow

- `schema::KINDS`, `KIND_OTHER`, `coerce_kind`, `FIELD_DEDUP_ID`, `FIELD_CONTEXT` and `ids::dedup_id_from_parts` are kept only for the reading modules. `STATUSES`, `COMPACTED_FIELDS` and `TERMINAL_DATE_FIELDS` are compiled for tests only.
- `edit` still refuses `summary`, `kind` and `area`; only the wording of that refusal changed.
- `clear_for_transition` already handles `parked` and `taken`. It clears `taken` on a move to `open`, so taking an item must stamp it afterwards.
