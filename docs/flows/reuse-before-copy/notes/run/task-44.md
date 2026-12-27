Status: done — one `is_lens_concern` in the catalogue replaces three tests of whether a cell concern is a lens

```toml run-note
files_touched = ["tomlctl/src/review/bounds.rs", "tomlctl/src/review/catalogue.rs", "tomlctl/src/review/cells/append.rs"]

[[provides]]
symbol = "review::catalogue::is_lens_concern"
path = "tomlctl/src/review/catalogue.rs"
use = "whether a cell concern names a lens rather than a probe or a check"
changed = ""

[[reuse]]
need = "whether a cell concern is a lens, a probe or a check"
found = "tomlctl/src/review/catalogue.rs bind_cell, an inline prefix test"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 44"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(bind_cell) | test(/^plan_duplicates::/) | test(/cells::append/)'"
result = "pass"
```

## What changed

- `tomlctl/src/review/catalogue.rs`: added `is_lens_concern`, true when the concern opens neither
  `probe:` nor `check:`. `bind_cell` calls it to refuse a concern bundled with lenses.
- `tomlctl/src/review/bounds.rs`: `copies_only` calls it in place of the colon test, and the comment
  explaining the colon is gone.
- `tomlctl/src/review/cells/append.rs`: `expected_agent` calls it. The import is written in this file
  because the import list its `super::*` brings in is in `cells/mod.rs`, which this task does not hold.

No present user sees a difference. The colon test and the prefix test could disagree only on a
concern with some other prefix, and `bind_cell` refuses any such concern that is not a lens.

`review/stats.rs` is unchanged: its tally leaves out probes alone. The `strip_prefix` branches in
`bind_cell` stay too, since they tell a probe from a check and read the rest of the name.

The first task check failed because the import in `append.rs` was missing; it passed once added.
The nextest run was an extra beyond the task check: 27 existing tests, all passed. No test was added.
The gate's reproduce check was not run here.
