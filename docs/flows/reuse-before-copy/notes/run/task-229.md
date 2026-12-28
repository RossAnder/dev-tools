Status: done — elaborate.md now excludes owners.toml and inputs.toml, with their sidecars, from the cold-read fan-out check

```toml run-note
files_touched = ["claude/skills/plan-engine/references/elaborate.md"]

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 229"
result = "pass"
```

## What changed

`claude/skills/plan-engine/references/elaborate.md`: "The excludes" in section 4c lists `.claude/owners.toml` and `.claude/inputs.toml`, each with its `.sha256`, as paths the other session may write, and the snapshot and check examples pass all four as `--exclude`. The fan-out script is unchanged.
