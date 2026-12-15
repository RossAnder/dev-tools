Status: done — `backlog edit` corrects every content field in place, and `backlog add` takes the same `--set` and `--set-file`

```toml run-note
files_touched = [
    "tomlctl/src/backlog/edit.rs",
    "tomlctl/src/backlog/fields.rs",
    "tomlctl/src/backlog/dispatch.rs",
    "tomlctl/src/backlog/add.rs",
    "tomlctl/src/cli/types/backlog.rs",
    "tomlctl/src/store_guard.rs",
    "tomlctl/tests/backlog_edit.rs",
    "tomlctl/tests/backlog_write.rs",
]

[[deviations]]
what = "Blank text or an empty list clears a field, whichever flag or key gives it"
why = "The design leaves an empty field out of the row. Before, only an emptied problem did this; an emptied origin, flow or base_sha was stored as an empty string. Refusing a blank value was the alternative, and would have broken the emptying of problem that already worked."

[[deviations]]
what = "A cleared kind becomes `unsorted`, a cleared area becomes the empty string, and clearing summary is refused"
why = "Every captured row carries a kind and an area, and the validator requires a summary."

[[deviations]]
what = "`--set`, `--set-file` and `--clear` also read `context` as `problem`, with the advisory"
why = "Through this milestone each verb takes the old name as the new one. Refusing it only in the new flags would give one verb two rules."

[[deviations]]
what = "`--tags` or `--evidence` may still be combined with the `--add-` and `--remove-` flags"
why = "Those amend the list after the replacement, as they did before; they do not give the field a second value."

[[deviations]]
what = "`backlog add` no longer needs `--summary` when `--set` or `--set-file` is given"
why = "Otherwise the parser would demand `--summary` beside `--set summary=`, which is then refused as given twice. A capture with no summary is still refused."

[[tangential]]
kind = "debt"
area = "tomlctl/README.md"
summary = "The README says new rows carry a `dedup_id` over kind, area and summary, and that `backlog edit` changes none of the three"
why = "Rows now carry `fingerprints` over area and summary, and edit changes all three fields."

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 3"
result = "pass"

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml --all-targets"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast -E 'test(/^(backlog|store_guard|fields)::/) | test(/^(backlog_write|backlog_edit|backlog_queue|backlog_convert|payload_toml|library_facade|store_guard|output_options)::/)'"
result = "pass"
```

## What changed

- `fields.rs`: `Content` holds what one call gives the content fields, each at most once. The flag form of `add` and `edit`, and the `edit` batch rows, all build one; the pairs of `--set` and `--set-file` go through the crate's shared field-flag reader, so `-` reads stdin. `refusal_for` moved here and names the owning verb from the table.
- `edit.rs`: an edit is an id, a `Content`, and additions to or removals from list fields. A kind is settled as a capture settles it: an old or unknown name is mapped, tagged and reported. Setting or clearing `need` drops `waits_on` unless the row ends at `waiting`. Correcting `summary` or `area` appends the new fingerprint; when another live or compacted row holds it, the edit is refused and names that row.
- `add.rs`: the flag form is read through `Content`. `--set` and `--set-file` beside `--json` are refused, as the other content flags are.
- `cli/types/backlog.rs`, `dispatch.rs`: the new flags. The help for `--kind`, `--on-duplicate` and the `context` flags now describes the current row.
- `store_guard.rs`: the message lists every field `edit` covers, and a unit test in `edit.rs` holds it to the field table.

## Notes for later tasks

- A `--set` value for a list field is split on commas with no escape, as `--tags` is. An entry holding a comma needs `--evidence`, `--add-evidence` or a batch row.
- The refusal for a field owned by triage names `backlog triage` without listing its modes, so a new mode needs no edit there.
- `backlog check` was not run against an edited item: it still reads the old rows until its own task lands. The tests show both wordings finding the item through `backlog add`.
- The reference pages under `claude/skills/tomlctl/references/` do not name the new flags yet; the task that rewrites them owns that.
