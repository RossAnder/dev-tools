Status: done — the list shapes, the id list, the NDJSON batch reader and the op dispatch are each written once

```toml run-note
files_touched = [
  "claude/skills/tomlctl/references/inputs.md",
  "tomlctl/src/capabilities.rs",
  "tomlctl/src/cli/dispatch.rs",
  "tomlctl/src/cli/dispatch/items.rs",
  "tomlctl/src/cli/types/backlog.rs",
  "tomlctl/src/cli/types/inputs.rs",
  "tomlctl/src/cli/types/items.rs",
  "tomlctl/src/cli/types/shared.rs",
  "tomlctl/src/cli/types/tasks.rs",
  "tomlctl/src/inputs.rs",
  "tomlctl/src/items/mod.rs",
  "tomlctl/src/items/ndjson.rs",
  "tomlctl/tests/backlog_read.rs",
  "tomlctl/tests/inputs.rs",
]

[[deviations]]
what = "`parse_ndjson_batch` now tags a malformed or non-object line with `arg` `ndjson`"
why = "it left the tag off, so switching readers alone would not have given `inputs handle` the arg; `parse_ndjson_objects` stays untagged because `--ruled-out` reads through it too"
means = "F471: read the batch with `parse_ndjson_batch`"

[[deviations]]
what = "the blank-note and repeated-id refusals moved from `handle_each` to `handle_rows`, and the empty-batch refusal is gone from `handle_each`"
why = "only `handle_rows` knows the source line, and dispatch is the one shipped caller of both; an empty batch is refused by the reader"
means = "F471: keep the empty-batch refusal only if a library caller is left"

[[deviations]]
what = "`TaskKeys` is deleted and `tasks show` takes `ItemIds`, with its `ID|REF,...` value name set by `mut_args`"
why = "it was the same list of text ids declared again, in a file this task holds; the visible help is unchanged"
means = "F470: move `ItemIds` and the two helpers to shared.rs"

[[deviations]]
what = "`tasks list --with` names its shape conflicts through `SHAPE_FLAGS` too"
why = "it was one more literal copy of the five flags; the conflicts are the same"
means = "F469: use the const for the `shape` group of the three list verbs and MUTEX_GROUPS"

[[provides]]
symbol = "cli::types::SHAPE_FLAGS"
path = "tomlctl/src/cli/types/shared.rs"
use = "the clap ids of the flags that each pick a list verb's output shape, for its `shape` ArgGroup"
changed = "`backlog list` refuses two of them in one call"

[[provides]]
symbol = "cli::types::ItemIds"
path = "tomlctl/src/cli/types/shared.rs"
use = "a list of text ids on the command line, positional or `--id`, split on commas; read with `into_ids`"
changed = "`inputs ack`, `handle` and `withdraw` now take commas and `--id`"

[[provides]]
symbol = "ids_help, ids_optional_under"
path = "tomlctl/src/cli/types/shared.rs"
use = "set the help of a flattened id list, or lift its requirement under a batch flag"
changed = ""

[[provides]]
symbol = "items::parse_ndjson_batch"
path = "tomlctl/src/items/ndjson.rs"
use = "read an --ndjson batch as (line, object) pairs, refusing an empty one"
changed = "a line that is not a JSON object is refused with `arg` `ndjson`, in every batch verb that uses it; the words are the same"

[[provides]]
symbol = "inputs::handle_rows"
path = "tomlctl/src/inputs.rs"
use = "read `inputs handle --ndjson` rows into distinct (id, note) pairs"
changed = "every bad row is refused as `line N: ...` with `arg` `ndjson`, and all unknown keys are named"

[[provides]]
symbol = "items::apply_op"
path = "tomlctl/src/items/mod.rs"
use = "apply one add, update or remove op to a row array, with an id index or by scanning"
changed = "a small batch with an op lacking `op` now gets the fuller text naming `id` and `json`; an update that has both an unknown id and a non-object `json` is refused for the id first"

[[reuse]]
need = "the output shapes that exclude each other"
found = "literal lists in items.rs, tasks.rs and capabilities.rs"
did = "new"

[[reuse]]
need = "a list of ids on the command line"
found = "tomlctl/src/cli/types/backlog.rs ItemIds"
did = "extended"

[[reuse]]
need = "read and check NDJSON rows"
found = "tomlctl/src/items/ndjson.rs parse_ndjson_batch, check_row_keys, row_string, row_err"
did = "extended"

[[reuse]]
need = "drop repeated ids"
found = "tomlctl/src/convert.rs distinct"
did = "called"

[[tangential]]
kind = "debt"
area = "tomlctl/src/io.rs"
summary = "the doc comment of `capture_row_id` still names `apply_op_indexed`, which is now `apply_op`"
why = "a reader searching for the name finds nothing"
proposal = "rename it in the comment"

[[tangential]]
kind = "defect"
area = "tomlctl/src/items/mod.rs"
summary = "in an array holding two rows with one id, an op batch of up to two updates changes the first such row and a larger batch the last, since `build_id_index` keeps the last index"
why = "the row an update reaches depends on the size of the batch; it was so before this change"
proposal = "keep the first index in `build_id_index` and in the add arm, and rebuild the index after a remove that took several rows"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 83"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast -E 'test(/^inputs::/) + test(/^items::/) + test(a_batch_applies_alike) + test(/shape_flags/) + test(/^capabilities::/) + test(tasks_list) + test(/^tasks_read::.*(with|show)/)'"
result = "pass"
```

## What changed

- `cli/types/shared.rs` holds `SHAPE_FLAGS`, `ItemIds`, `ids_help` and `ids_optional_under`. `backlog list` gained the `shape` group. `items list`, `tasks list` and `capabilities::MUTEX_GROUPS` use the constant. The capabilities tests keep their own literal lists.
- `cli/types/inputs.rs` flattens `ItemIds` into `ack`, `handle` and `withdraw`. `handle --ndjson` excludes `ids`, `--id` and `--note`.
- `inputs.rs` and `cli/dispatch.rs` read the batch with its source lines. An unknown record id in a batch is still refused by its id, without a line, since that is found under the store's lock.
- `items/ndjson.rs` lost `parse_ndjson` and `parse_ndjson_lines`. Their tests for blank lines and the TOML hint now cover `parse_ndjson_objects`.
- `items/mod.rs` has one `apply_op`. `apply_single_op`, `apply_op_indexed` and `items_update_value_to` are gone, and `update_at_index` does every merge. An array key that holds something other than an array still gets its own refusal in a small batch. A new test applies one batch with and without the index and compares the results.
- `cli/dispatch/items.rs` calls `convert::distinct`.
- `inputs.md` says that ids take commas and `--id`, and that a bad batch row is refused by its line.

The first task check failed to compile on an import path in `capabilities.rs`; after that was fixed the second passed whole. The narrow run passed all 147 tests it selected.
