Status: done — `parse_citation` takes its path from `site_path` and reads the first position after it

```toml run-note
files_touched = ["tomlctl/src/review/query.rs"]

[[provides]]
symbol = "review::query::parse_citation"
path = "tomlctl/src/review/query.rs"
use = "read a citation's repo-relative path and first line or line range"
changed = "a `path:line:col` or comma-list citation is now read, taking the first position"

[[reuse]]
need = "the path a citation names, less its position"
found = "tomlctl/src/convert.rs site_path"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 123"
result = "pass"
```

## What changed

`tomlctl/src/review/query.rs`: `parse_citation` calls `crate::convert::site_path` for the path, then parses the text between the following `:` and the next `:` or `,` as a line or `a-b` range. The whitespace, path, zero and reversed-range refusals are unchanged. `citation_forms` gained the `path:line:col` and comma-list cases.

The `reproduce-status` accept check is run by the gate and was not run here.
