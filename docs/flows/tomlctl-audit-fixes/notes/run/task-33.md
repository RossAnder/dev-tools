Status: done — Report doc comment now says each invocation appends and a re-record replaces the newest.

```toml run-note
files_touched = ["tomlctl/src/plan/schema.rs"]

[[checks]]
command = "! grep -q 'appended, never merged' tomlctl/src/plan/schema.rs"
result = "pass"
```

## What changed
`tomlctl/src/plan/schema.rs`: reworded the doc comment on `Report` (two lines). No code change; rustfmt check clean.
