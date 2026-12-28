Status: done — item list rows fold a multi-line summary to one line

```toml run-note
files_touched = ["glimpse/src/view/items.rs"]

[[reuse]]
need = "fold text to one line"
found = "tomlctl/src/lib.rs one_line"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 122"
result = "pass"

[[checks]]
command = "cargo test --manifest-path glimpse/Cargo.toml a_summary_with_a_line_break"
result = "pass"
```

## What changed

`glimpse/src/view/items.rs`: `summary_cell` passes `row.summary` through `tomlctl::one_line` before cutting it to width. A new test draws a row whose summary holds a line break and expects one space between its lines.
