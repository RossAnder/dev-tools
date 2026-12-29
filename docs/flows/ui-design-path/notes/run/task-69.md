Status: done — an unquoted `url(//host/x)` no longer opens a line comment

```toml run-note
files_touched = ["tomlctl/src/design/looks.rs"]

[[reuse]]
need = "telling that a position stands just inside url("
found = "tomlctl/src/design/looks.rs hex"
did = "followed"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 69"
result = "pass"
```

## What changed

`tomlctl/src/design/looks.rs`: `Page::drop_comments` lets `//` open no comment when the text before it, trailing whitespace trimmed, ends with `url(` in any letter case. A new unit test covers a `.scss` sheet and a `.vue` style block.

`hex` keeps its own `url(` test: it trims quotes rather than whitespace and matches case exactly, so sharing one helper would change which hex words it reports.
