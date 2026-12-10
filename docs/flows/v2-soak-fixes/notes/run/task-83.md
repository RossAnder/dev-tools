Status: done — added plan/spec-git-index to the check.rs module doc warning list

```toml run-note
files_touched = ["tomlctl/src/plan/check.rs"]

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 83"
result = "pass"
```

## What changed
tomlctl/src/plan/check.rs: module doc warning list now includes `plan/spec-git-index` after `plan/proof-unreadable`, rewrapped onto the next line.
