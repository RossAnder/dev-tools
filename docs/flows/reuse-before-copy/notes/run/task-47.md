Status: done — the duplicates round-trip fixture now fills `item` and `why`

```toml run-note
files_touched = ["tomlctl/src/plan/schema_duplicates.rs"]

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 47"
result = "pass"
```

## What changed

`tomlctl/src/plan/schema_duplicates.rs`: in the test fixture `store()`, `item` and `why` hold non-empty values, so the round trip through rendered text fails if either is read under the wrong key.
