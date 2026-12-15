Status: done — both README edits applied

```toml run-note
files_touched = ["glimpse/README.md"]

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 56"
result = "pass"
```

## What changed

glimpse/README.md: the writing paragraph now says a take also writes `need` and `waits_on`; the theme table row says `item_parked` colours a promoted item and `item_declined` both dismissed and parked. `class_name` no longer exists in glimpse/src/view/items.rs; the mapping now lives in glimpse/src/theme.rs (Promoted takes item_parked, Parked and Declined take item_declined), which matches the finding. The task check ran no checks (none cover the file).
