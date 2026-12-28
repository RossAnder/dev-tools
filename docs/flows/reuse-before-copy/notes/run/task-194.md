Status: done — one function replaces a flow's registry rows, and the evidence help names no widths

```toml run-note
files_touched = ["tomlctl/src/flow/active.rs", "tomlctl/src/cli/types/backlog.rs"]

[[provides]]
symbol = "flow::active::replace_slug_rows"
path = "tomlctl/src/flow/active.rs"
use = "put one row in place of all of a flow's registry rows, where the first stood, or append it"
changed = ""

[[reuse]]
need = "drop a flow's rows and put one back"
found = "tomlctl/src/flow/active.rs drop_slug_rows"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 194"
result = "pass"
```

## What changed

`tomlctl/src/flow/active.rs`: added `replace_slug_rows` beside `drop_slug_rows`; `upsert_entry` and `touch` call it. The one-writer-of-a-whole-row sentence moved from `upsert_entry` to the new function.

`tomlctl/src/cli/types/backlog.rs`: the help of `backlog evidence dir` says ids widen on collision and names no widths.

`ids.rs` and `backlog.md` were left as they are.

The task check does not run the tests of `flow/active.rs` or `tomlctl/tests/flow_active.rs`; they are unchanged and run at the milestone gate.
