Status: done — the owner store loads, answers which entries touch a set of files, takes appends, and is registered as a store

```toml run-note
files_touched = [
  "tomlctl/src/concern_owners.rs",
  "tomlctl/src/lib.rs",
  "tomlctl/src/generated.rs",
  "tomlctl/src/layout.rs",
  "tomlctl/src/store_guard.rs",
  "tomlctl/src/flow/tracking.rs",
  "tomlctl/src/plan/claims.rs",
  "tomlctl/src/plan/holders.rs",
  "tomlctl/src/review/bounds.rs",
]

[[deviations]]
what = "`append` takes a third argument, `integrity: IntegrityOpts`"
why = "every store writer in the crate takes it, and the owners verbs need it to honour the write-integrity flags"
means = "the detail's `append(root, row)`"

[[deviations]]
what = "The store carries a top-level `last_id` integer, the highest id number minted, and `last_updated` as inputs.toml does"
why = "rows can be removed, so one past the highest id present would give a removed row's id out again; a store without `last_id` falls back to the highest id present"
means = "the detail's `schema_version` and `[[owners]]` only"

[[deviations]]
what = "The absolute-path and `..` test moved from holders.rs to `claims::escapes`, which both modules call"
why = "the owner path needs the same rule and `plan::holders` is private to `plan`; a second copy was the alternative. The refusal of a `..` path in `plan request add` now also ends with `; a request names a repo-relative path`"
means = "none named"

[[tangential]]
kind = "defect"
area = "tomlctl/src/generated.rs"
summary = "A file of another type under a `**` glob counts as touching it: `schema/x.ts` touches `schema/**/*.json`"
why = "folder_holds cannot tell a file entry from a folder entry, so it returns true at the first `**`; a generator, and now an owner entry, can be reported for a file its glob does not match"
proposal = "Have PathGlobs::touches take whether the entry is a folder, or treat an entry whose last segment has an extension as a file"

[[tangential]]
kind = "debt"
area = "tomlctl/src/flow/tracking.rs"
summary = "A clone already in local mode keeps its old exclude block, without the owners.toml pattern, until the mode is set again"
why = "its first owner entry would show as an untracked file in a clone that asked for its stores to be hidden"

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 1"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --lib -E 'test(/^(generated|layout|store_guard|flow::tracking|plan::claims|plan::holders|review::bounds)::/)'"
result = "pass"
```

## What changed

- `concern_owners.rs` (new): `STORE`, `load(root) -> Result<Vec<Owner>, String>`, `touched(entries, files) -> Vec<&Owner>` and `append(root, &NewOwner, integrity) -> Result<Appended>`. `Appended` holds the `id` and whether a row was `replaced`. `append` checks the whole store after its edit and writes nothing when any row is malformed. A replaced row keeps its `id`, `added` and concern text as first written. `source` is required and must not be blank.
- `generated.rs`: the glob matching is now `PathGlobs` (`new`, `touches`), used by the generators and the owner entries. Which generators match is unchanged.
- `claims.rs`: `escapes`, and the owner store among the exempt stores, which `plan emit lane-check` and `plan commit-paths` read.
- `holders.rs`, `layout.rs`, `store_guard.rs`, `flow/tracking.rs`, `review/bounds.rs`: the store path is registered beside `.claude/inputs.toml`. The guard's message names `owners add` and `owners remove`.
- `lib.rs`: the `mod` line.

## For the tasks that build on this

- `concern_owners.rs` has a module-wide `allow(dead_code)`, because nothing calls it yet. Remove it, with its comment, once every function has a caller.
- A verb that removes a row must keep `last_id`. When that key is missing from the store, it must first set it to the highest id present.
- `paths` entries are globs. A literal path holding `[`, `{`, `*` or `?`, such as a `[slug]` route directory, must be escaped before it is given to `append`, or it will not match its own file. `glob_literal` in `review/bounds.rs` escapes all of these but `{`, and is private there.

The 55 tests of the edited modules pass. The integration tests were not run here; the gate runs them.
