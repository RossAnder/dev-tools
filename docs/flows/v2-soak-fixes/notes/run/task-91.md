Status: done — a colon no longer counts as a clause start in plan/spec-git-index prose

```toml run-note
files_touched = ["tomlctl/src/plan/check/git_index.rs"]

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 91"
result = "pass"
```

## What changed
`tomlctl/src/plan/check/git_index.rs`: dropped `:` from the lead-in clause-start characters and added an assertion in `spec_git_index_prose_needs_an_instruction` using the task 6 detail text as a non-hit. The formatter applied its own fix to the file. Task check exited 0.
