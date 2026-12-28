Status: done — the backlog's reading verbs call the shared readers, stamp, git, refusal and layout helpers and keep no private copy of them

```toml run-note
files_touched = [
  "tomlctl/src/backlog/check.rs",
  "tomlctl/src/backlog/cluster.rs",
  "tomlctl/src/backlog/compact.rs",
  "tomlctl/src/backlog/convert.rs",
  "tomlctl/src/backlog/dispatch.rs",
  "tomlctl/src/backlog/next.rs",
  "tomlctl/src/backlog/reconcile.rs",
  "tomlctl/src/backlog/target.rs",
]

[[deviations]]
what = "convert.rs `backup_dir` runs git through `git_quiet`, which starts it with `git_at`, and not through `git_stdout`"
why = "it falls back to looking for `.git` when git fails, so it wants no error"
means = "call git_stdin::git_at and git_stdin::git_stdout"

[[deviations]]
what = "reconcile.rs reads its rows with `convert::item_str`, where the detail names `convert::str_field`"
why = "its rows are held as TOML values, not tables"
means = "convert::str_field in reconcile.rs"

[[deviations]]
what = "two copies the detail does not list went too: compact.rs `id_of` calls `io::item_id`, and reconcile.rs collects a row's commits with `convert::distinct`"
why = "the outcome asks that these files keep no private copy of a shared helper, and both give the same result"
means = ""

[[reuse]]
need = "read a row's text field"
found = "tomlctl/src/convert.rs item_str, str_field"
did = "called"

[[reuse]]
need = "read a row's id"
found = "tomlctl/src/io.rs item_id"
did = "called"

[[reuse]]
need = "keep the first of each repeated value"
found = "tomlctl/src/convert.rs distinct"
did = "called"

[[reuse]]
need = "read a stored date, native or quoted"
found = "tomlctl/src/time.rs as_date"
did = "called"

[[reuse]]
need = "stamp the store as updated"
found = "tomlctl/src/backlog/schema.rs stamp_root"
did = "called"

[[reuse]]
need = "run git quietly in a folder"
found = "tomlctl/src/git_stdin.rs git_quiet"
did = "called"

[[reuse]]
need = "a validation refusal that is its message alone"
found = "tomlctl/src/errors.rs refusal"
did = "called"

[[reuse]]
need = "the value of a flag or its -file twin"
found = "tomlctl/src/io.rs literal_or_file"
did = "called"

[[reuse]]
need = "the flows folder, the context file's name and the closed status"
found = "tomlctl/src/layout.rs flows_dir, CONTEXT_FILE; tomlctl/src/flow/schema.rs STATUS_COMPLETE"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 93"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --lib -E 'test(/^backlog::(compact|reconcile|convert)::tests::/)'"
result = "pass"
```

## What changed

- `check.rs`, `cluster.rs`, `compact.rs`, `convert.rs`, `reconcile.rs`: the private text readers are gone, or, for `Row::text` in `check.rs`, call `item_str`.
- `compact.rs`, `reconcile.rs`: stamp the store with `stamp_root`, which refuses a store whose root is no table. Neither could reach the stamp with such a store before, so nothing printed changes.
- `compact.rs`, `next.rs`: read stored dates with `as_date`.
- `convert.rs`: refuses with `errors::refusal`. The search for the git directory now also ignores `GIT_INDEX_FILE` and `GIT_OBJECT_DIRECTORY`, neither of which changes its answer.
- `dispatch.rs`: `literal_or_file` comes from `io.rs`.
- `target.rs`: the flows folder, the context file's name and the closed status come from their homes. It neither reads a status from a path nor writes one, so `status_of` and `set_status` have no use there.

The first task check failed on a test in `reconcile.rs` that still named a dropped import, now fixed, and on `review/add.rs`, which another task was editing. The second passed every check.
