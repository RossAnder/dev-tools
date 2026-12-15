Status: done — rewrote the capability step's stale-binary sentence in the /plan pre-flight

```toml run-note
files_touched = ["claude/commands/plan.md"]

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 60"
result = "pass"
```

## What changed
`claude/commands/plan.md` step 3 of the pre-flight now reads: print the error, name `cargo xtask install tomlctl` and stop. The installed binary predates the verbs the plan and its Review step run, and no Workflow may launch against a binary that cannot apply its findings. The duplicate "stop and name" clause is gone.
