Status: done — the op pipeline is reduced to typed row edits, unknown-id refusals name the right array, and the unset-`id` rebuild is tested

```toml run-note
files_touched = ["tomlctl/src/items/mod.rs", "tomlctl/src/ledgers.rs", "tomlctl/tests/items_get_ids.rs"]

[[provides]]
symbol = "items::apply_row_edits"
path = "tomlctl/src/items/mod.rs"
use = "apply a batch of guarded row edits (`RowEdit`) to a copy of a store, returning `EditedRows`: the new document, the ids updated and the stale edits"
changed = "replaces `compute_apply_mutation_with`; an edit that fails is named `updating <id>` where it was `op[<n>] failed`"

[[provides]]
symbol = "items::no_row_err"
path = "tomlctl/src/items/mod.rs"
use = "refuse an id no row of an array holds (private to the module)"
changed = "for an array other than `items`, the suggested `items list` command carries `--array <name>`"

[[reuse]]
need = "refuse an id no row holds"
found = "tomlctl/src/items/mod.rs, the same text at each site"
did = "extended"

[[reuse]]
need = "a typed row edit"
found = "tomlctl/src/ledgers.rs RowEdit, moved to tomlctl/src/items/mod.rs"
did = "extended"

[[tangential]]
kind = "debt"
area = "tomlctl/src/cli/types/mod.rs"
summary = "The feature list holds a comment about `expect` and `--on-stale` on `items apply`, a verb that is gone, above the `sweep` entry it does not describe"
why = "It names a verb and a flag that do not exist"
proposal = "Delete the comment line"

[[tangential]]
kind = "debt"
area = "tomlctl/src/backlog/schema.rs"
summary = "The predicate for an empty JSON value (`null`, an empty string, an empty list) is written three times: `is_empty_json` in items/mod.rs and backlog/schema.rs, and `is_empty` in ledgers.rs"
why = "A change to what counts as empty would reach one of the three"
proposal = "Make the one in items/mod.rs visible to the crate and call it from the other two"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 215"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^items::tests::/) | test(/^ledgers::/) | test(/^items_get_ids::/) | test(/^library_facade::/)'"
result = "pass"
```

## What changed

`tomlctl/src/items/mod.rs`

- `apply_row_edits` takes typed `RowEdit`s and updates or skips each. The add and remove arms, the JSON op parsing, `no_remove`, `StalePolicy`, `GuardedPlan`, `items_remove_from` and the test-only wrappers are gone, with the tests that covered only those. `items_add_value_to` and `MutationPlan` stay.
- `update_at_index` is folded into `apply_row_edit`, which finds its row once, so the `expect` check and the merge work on the same row. An index out of step still fails, now as `id-index drift: no item with id = ...`.
- `no_row_err` builds every refusal of an unknown id.
- The tests for `expect`, `unset` and the id index are rewritten over `RowEdit`. A new one unsets an `id` part-way through an indexed batch and checks the later edits reach their rows, compared with the same edits applied one at a time. I did not remove the rebuild clause to watch it fail, since other work was compiling in the same tree. By reading, a stale index would send the second edit to the row that lost its id, which is refused as drift.
- A new test checks the suggested command at every refusal site, for `items` and for another array.

`tomlctl/src/ledgers.rs`: `write_guarded` passes its edits directly. Rows that are gone are still reported stale on `id`, ahead of the other stale edits, as before.

`tomlctl/tests/items_get_ids.rs`: a new test runs the command the refusal suggests, with and without `--array`, and checks that it lists the ids of that array.

The first task check reported its lint as noise, from an unfinished edit in `tomlctl/src/agents/audit.rs`. The later calls passed in full. The 68 tests run by hand passed; after them only a comment in the module header was rewrapped.

The anchor of F572 no longer holds: its quoted clause remains, but its indentation and place changed when the function around it was rewritten.

The recorded owner "applying one op to a row array" still points at the right file, though its wording predates typed edits.
