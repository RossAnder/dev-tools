Status: done — input ids are minted by the shared numbering rule, and a migration that removes a record retires its number

```toml run-note
files_touched = ["tomlctl/src/inputs.rs", "tomlctl/src/items/mod.rs", "tomlctl/src/migrate_support.rs"]

[[provides]]
symbol = "items::items_next_id_in"
path = "tomlctl/src/items/mod.rs"
use = "mint the next `{prefix}{n}` id of any array, past both its rows and the store's `[id_high_water]` mark"
changed = ""

[[provides]]
symbol = "migrate_support::remove_input_records"
path = "tomlctl/src/migrate_support.rs"
use = "drop input records by id during a migration"
changed = "the store it writes gains `[id_high_water]` with the highest number removed"

[[reuse]]
need = "mint an input record's id past retired numbers"
found = "tomlctl/src/items/mod.rs items_next_id_in"
did = "extended"

[[reuse]]
need = "retire the number of a removed input record"
found = "tomlctl/src/items/mod.rs record_id_high_water"
did = "called"

[[tangential]]
kind = "debt"
area = "claude/skills/flow-contract-user-inputs/SKILL.md"
summary = "The Shape bullet under The store lists the root keys of inputs.toml without `[id_high_water]`, and the Ids bullet gives only withdrawal as the reason an id is not reused; the `id_high_water` row of tomlctl/README.md names the task, plan and review stores but not inputs"
why = "A migration that removes an input record now writes that table, so a reader of the contract meets a key it does not name"
proposal = "Name the optional `[id_high_water]` table in the Shape and Ids bullets, and add the inputs store to the README row"

[[tangential]]
kind = "debt"
area = "tomlctl/src/errors.rs"
summary = "A doc comment at tomlctl/src/errors.rs:44 names `items_next_id`, a function that does not exist under tomlctl/src"
why = "A reader looking for the function finds nothing"
proposal = "Name `items_next_id_in` or drop the mention"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 85"
result = "pass"
```

## What changed

- `tomlctl/src/inputs.rs`: `next_id` is gone. `add` and `answer` mint through `items_next_id_in` with the
  `inputs` array and the prefix `I`, now the constant `ID_PREFIX`, which the id check reads too. `write` hands its
  closure the whole document, and each verb takes the rows from it. The new test
  `a_removed_input_id_is_not_handed_out_again` adds two records, removes the second and expects the next to be I3.
- `tomlctl/src/items/mod.rs`: `items_next_id_in` is `pub(crate)`. Its doc comment now states what a caller
  must do and no longer names a function that does not exist. Its behaviour is unchanged.
- `tomlctl/src/migrate_support.rs`: `prune_array` records the removed numbers in the same write when the rows
  are picked by `id`. Pruning the flow registry, which picks by `slug`, records nothing.

A store from which a record was removed before this change carries no mark, so a number lost then can still be
given out once more.
