Status: done — module header no longer mentions the milestone Workflow copying the path rule

```toml run-note
files_touched = ["tomlctl/src/plan/claims.rs"]

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 52"
result = "pass"
```

## What changed

`tomlctl/src/plan/claims.rs`: the module header's last sentence now ends at "The module is pure: no git and no file system."; the clause about the milestone Workflow's rules is removed. Comment-only edit.
