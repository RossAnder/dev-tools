Status: done — a sealed cell's reply entries are built by the one cell-return entry

```toml run-note
files_touched = ["tomlctl/src/review/add.rs", "tomlctl/tests/review_add.rs"]

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 71"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^review_add::(a_sealed_cells_reply|sealed_cell_refuses)/)'"
result = "pass"
```

## What changed

- `tomlctl/src/review/add.rs`: `refuse_sealed` builds a small JSON row from the stored finding and passes it to `cell_return_entry`, so the keys of the reply entry are named in one place.
- `tomlctl/tests/review_add.rs`: a new test covers a sealed cell with one row naming a `same_as` and one not, and asserts the summary text.

A sealed cell's entry now gains `same_as: true` when its row names one, and prints the summary text where it printed `summary: null` (`Finding::text` does not read the core `summary` field). The second change was asked for in request Q5, item c1, ruled `granted`.
