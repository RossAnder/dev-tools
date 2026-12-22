Status: done — `owners add`, `owners remove` and `owners list` work over the owner store, and tomlctl reports the `owners` capability

```toml run-note
files_touched = [
  "tomlctl/src/cli/types/owners.rs",
  "tomlctl/src/cli/types/mod.rs",
  "tomlctl/src/cli/types/cmd.rs",
  "tomlctl/src/cli/dispatch.rs",
  "tomlctl/src/concern_owners.rs",
  "tomlctl/tests/owners.rs",
  "tomlctl/tests/it.rs",
  "tomlctl/tests/output_options.rs",
  "tomlctl/tests/capabilities.rs",
  "tomlctl/README.md",
  "claude/skills/tomlctl/references/owners.md",
  "claude/skills/tomlctl/references/capabilities.md",
  "claude/skills/tomlctl/SKILL.md",
]

[[deviations]]
what = "`owners add` writes through a new `concern_owners::append_all`; `append` keeps its signature and calls it with one row"
why = "calling `append` per `--ndjson` row would leave the earlier rows written when a later one is refused; the batch is now one write, all or none"
means = "the detail's `through concern_owners::append`"

[[deviations]]
what = "A batch naming one concern twice is refused"
why = "the second row would replace the first in the same call; `inputs handle --ndjson` refuses a repeated id for the same reason"
means = "the detail does not say"

[[deviations]]
what = "`owners list --touching` refuses an absolute path or one with a `..` segment"
why = "such a path can match no entry, and an empty answer would read as `nothing owns this`"
means = "the detail does not say"

[[deviations]]
what = "`owners remove` does not validate the rows it leaves"
why = "a malformed row makes `add` and `list` refuse the whole store, so `remove` has to be able to take that row out"
means = "the detail does not say"

[[tangential]]
kind = "debt"
area = "claude/skills/tomlctl/references"
summary = "Three tables in other reference files list `inputs` but not `owners`: rows and header per command in output-options.md, the `--verify-integrity` matrix and exclude-block list in flow.md, and the owned stores in write.md"
why = "an agent reading them will not learn that `owners list` has a `path` header, takes `--verify-integrity`, or that `set` refuses the owner store"
proposal = "Add an `owners list` row to output-options.md and flow.md, and `.claude/owners.toml` to the owned stores in write.md and the exclude-block sentence in flow.md"

[[tangential]]
kind = "debt"
area = "tomlctl/src/cli/types/shared.rs"
summary = "The help text of `--strict-read` and `--raw-store` names the stores and verbs each covers and leaves out `owners`"
why = "`--help` understates what both flags do"
proposal = "Add `owners list` to the `strict_read` text and `owners` to the `raw_store` text"

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 2"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast -E 'test(/^(owners|output_options|capabilities|store_guard)::/) | test(/^concern_owners::/) | test(/^integration::capabilities/) | test(every_test_file)'"
result = "pass"
```

## What changed

- `cli/types/owners.rs` (new), `cli/types/cmd.rs`, `cli/types/mod.rs`, `cli/dispatch.rs`: the `owners` group, its place in `SUBCOMMANDS` and its name in `FEATURES`.
  - `add` prints `ok`, `path`, `added` and `replaced`. A refused row is `kind=validation`; the message says `owner row` and the key, with the line number under `--ndjson`.
  - `remove` prints `ok`, `path` and `removed`, and names every unknown id before writing anything.
  - `list` prints `path` and `owners`, with `paths` always an array.
- `concern_owners.rs`: `append_all`, `remove`, `list` and `parse_new`. The write and the row checks are now shared by all of them. `remove` records `last_id` when the store lacks it, so a removed id is never minted again. The module-wide `allow(dead_code)` is gone, since every function now has a caller; `append`'s only caller is `review/reconcile.rs`, whose edit is uncommitted in this tree.
- `tests/owners.rs` (new), `it.rs`, `output_options.rs`, `capabilities.rs`: eight tests of the verbs, one output-options case per verb with an owner entry in the fixture, and the capability and `--help` pins.
- `references/owners.md` (new), `references/capabilities.md`, the tomlctl skill and `tomlctl/README.md`: the store shape, the flag tables, who writes and reads the store, and the new rows.

The reference names `tasks update` as a writer. That part belongs to a later task of this milestone and is not built yet.

The second check selected 117 tests, all passing. The command recorded here drops two redundant filter terms from the one that was run. The full suite was not run.
