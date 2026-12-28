Status: done — the doc of `Look::why` now names the picked option's label

```toml run-note
files_touched = ["tomlctl/src/plan/schema_look.rs"]

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 239"
result = "pass"
```

## What changed

`tomlctl/src/plan/schema_look.rs`: the doc line on `Look::why` reads "The user's own words, or the picked option's label when they wrote none."
