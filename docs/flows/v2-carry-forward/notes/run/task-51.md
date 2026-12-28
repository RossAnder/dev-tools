Status: done — removed the test that hand-copied the required feature names

```toml run-note
files_touched = ["tomlctl/tests/capabilities.rs"]

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 51"
result = "pass"
```

## What changed

`tomlctl/tests/capabilities.rs`: deleted `require_lists_every_new_feature` with its doc comment and `#[test]` attribute. Nothing else changed.
