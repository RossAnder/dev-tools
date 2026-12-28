Status: done — a batch of updates changes the first row holding an id, whatever its size

```toml run-note
files_touched = ["tomlctl/src/items/mod.rs"]

[[deviations]]
what = "The index is also rebuilt after an update op that changes or unsets a row's `id`, which the means does not name"
why = "With the first index kept, a batch that renames R1, adds a new R1 and then updates R1 would be refused, though it is accepted today: the add used to overwrite the stale entry. Overwriting only stale entries in the add arm was the alternative, but it leaves the renamed row unreachable by its new id"
means = "Keep the first index in `build_id_index` and in the add arm of `apply_op`, and rebuild the index after a remove that took more than one row"

[[reuse]]
need = "rebuild the id index after an op the in-place upkeep cannot follow"
found = "tomlctl/src/items/mod.rs build_id_index"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 140"
result = "pass"
```

## What changed

`tomlctl/src/items/mod.rs`:

- `build_id_index` and the add arm of `apply_op` keep the first index for an id, the row the scan finds.
- The remove arm shifts the later indexes in place only when it took one row, and rebuilds the index otherwise.
- The update arm rebuilds the index when the patch gives the row another `id` or unsets it.
- The existing with-and-without-index test now goes through a helper that applies the ops as one batch and as batches of one, and compares the two documents. Four tests use it for a repeated id, an add of a held id, a remove that took two rows, and an update that changed an id.

The first three new tests were run before the fix and failed. The id-change test was added with its fix, so it was never seen failing.

## What a user sees differently

A batch of three or more updates that renames a row and then names it by its new id now succeeds, as smaller batches already did. Before, it was refused with "no item with id". No batch accepted before is refused by this change.

For a store with no repeated id, the index is built once and kept in place, except in a batch that changes an id, where it is rebuilt after that op.
