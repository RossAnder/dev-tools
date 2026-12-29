Status: done — the four copies in the review module are gone and every user calls the one version

```toml run-note
files_touched = ["tomlctl/src/review/cells/mod.rs", "tomlctl/src/review/cells/propose.rs", "tomlctl/src/review/catalogue.rs", "tomlctl/src/review/tier.rs", "tomlctl/src/review/resolve.rs", "tomlctl/src/review/verdict.rs", "tomlctl/src/review/triage.rs", "tomlctl/src/review/stats.rs", "tomlctl/src/review/survey.rs", "tomlctl/src/review/runs.rs"]

[[provides]]
symbol = "catalogue::per_cell_max"
path = "tomlctl/src/review/catalogue.rs"
use = "the most lenses one review cell bundles at a depth"
changed = ""

[[provides]]
symbol = "catalogue::CHECKS_PER_CELL"
path = "tomlctl/src/review/catalogue.rs"
use = "the most checks one review cell runs, at any depth"
changed = ""

[[provides]]
symbol = "tier::stamp_tier"
path = "tomlctl/src/review/tier.rs"
use = "stamp the tier of a stored finding as it opens; does nothing outside flow mode or when the tier cannot be computed"
changed = ""

[[provides]]
symbol = "survey::line_count"
path = "tomlctl/src/review/survey.rs"
use = "the lines of a file's bytes, an unterminated last line included"
changed = ""

[[reuse]]
need = "how many concerns a cell may hold"
found = "tomlctl/src/review/cells/mod.rs per_cell_max"
did = "extended"

[[reuse]]
need = "how many checks a cell may hold"
found = ""
did = "new"

[[reuse]]
need = "stamp the tier of a finding as it opens"
found = "tomlctl/src/review/resolve.rs stamp_tier"
did = "extended"

[[reuse]]
need = "group linked findings"
found = "tomlctl/src/union_find.rs root, union"
did = "called"

[[reuse]]
need = "count the lines of a file"
found = "tomlctl/src/review/survey.rs line_count"
did = "extended"

[[tangential]]
kind = "debt"
area = "tomlctl/src/review/fields.rs"
summary = "The field table writes the most concerns of a cell as a bare `.items(3)` on the `concerns` field, apart from `per_cell_max` and `CHECKS_PER_CELL` in catalogue.rs"
why = "Raising either limit in catalogue.rs would still be refused by the field table"
proposal = "Take the bound from catalogue.rs"

[[tangential]]
kind = "debt"
area = "tomlctl/src/union_find.rs"
summary = "The module header names its users, and the list does not include `review stats`"
why = "A list of callers in a header goes stale with each new caller"
proposal = "Drop the list of callers from the header"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 129"
result = "pass"
```

## What changed

- `catalogue.rs`: holds `per_cell_max`, moved from `cells/mod.rs`, and `bind_cell` calls it. The limit of three checks per cell was also written out, once here and three times in `cells/propose.rs`; it is now `CHECKS_PER_CELL`. Both refusals keep their wording.
- `cells/propose.rs`: takes both limits from `catalogue.rs`.
- `tier.rs`: holds `stamp_tier`, moved from `resolve.rs`; `stamp` is now private to the module. `resolve.rs`, `verdict.rs` and `triage.rs` call `stamp_tier`. `triage.rs` finds the finding by its position so that it can pass it on.
- `stats.rs`: calls `root` and `union` from `src/union_find.rs`.
- `runs.rs`: calls `line_count` from `survey.rs`.

## The cluster root in `review stats`

The old code made the last link's end the root, and `union` makes the lowest index the root. `run_yield` uses the root only as the key of its cluster map. It then walks the map's values and adds to counters, so neither the key nor the order of the walk reaches the output.

No present user of any of the four sees a difference.
