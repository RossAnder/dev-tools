Status: done — agents.md and flow.md corrected for tracking, default patterns and --verify-integrity

```toml run-note
files_touched = ["claude/skills/tomlctl/references/agents.md", "claude/skills/tomlctl/references/flow.md"]

[[reuse]]
need = "keeping the flow stores out of git"
found = "claude/skills/tomlctl/references/flow.md flow tracking"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 173"
result = "pass"
```

## What changed

- `agents.md`: the advice on ignoring `.claude/` now points to `flow tracking --set local`. The prose list of the audit's default patterns is gone, and the one pattern only it named is in the `--pattern` row.
- `flow.md`: the `--verify-integrity` section names the verbs that refuse the flag, and the table keeps only rows with a note, `sweep` and `flow doctor`. The refusing verbs match what `tomlctl capabilities --get commands` prints.

The paragraph under the table still says why `blocks verify` and `sweep` take no flag; it was not part of the finding and is unchanged.
