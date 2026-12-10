Status: done — local-mode approve refusal now names still-tracked flow files and the untrack command

```toml run-note
files_touched = ["tomlctl/src/plan/approve.rs"]

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 73"
result = "pass"
```

## What changed
`refuse_uncommitted` in tomlctl/src/plan/approve.rs: when local mode and dirty entries remain, it refuses with a local-mode message pointing to `tomlctl flow tracking --set local --untrack`. The tracked/unset message is unchanged.
