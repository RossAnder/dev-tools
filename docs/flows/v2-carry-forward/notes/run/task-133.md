Status: done — the field table takes its bound on a cell's concerns from the catalogue

```toml run-note
files_touched = ["tomlctl/src/review/catalogue.rs", "tomlctl/src/review/fields.rs", "tomlctl/src/union_find.rs"]

[[provides]]
symbol = "catalogue::CONCERNS_PER_CELL"
path = "tomlctl/src/review/catalogue.rs"
use = "the most concerns a review cell of any kind holds; no per-kind limit may exceed it"
changed = ""
owns = "how many concerns a review cell may hold"

[[reuse]]
need = "the table's bound on a cell's concerns"
found = "tomlctl/src/review/catalogue.rs per_cell_max, CHECKS_PER_CELL"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 133"
result = "pass"
```

## What changed

- `tomlctl/src/review/catalogue.rs`: added `CONCERNS_PER_CELL`; `CHECKS_PER_CELL` and the non-deep arm of `per_cell_max` read it. The limits are unchanged.
- `tomlctl/src/review/fields.rs`: the `concerns` field of a cell takes `CONCERNS_PER_CELL` in place of a number.
- `tomlctl/src/union_find.rs`: the module header no longer lists its callers.

No present user of either copy sees anything differently.
