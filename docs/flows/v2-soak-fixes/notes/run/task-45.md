Status: done — fanout-check.sh excludes other slugs' open-run flow directories and the backlog store, and cold-read.md says 2000

```toml run-note
files_touched = ["claude/skills/plan-v2-engine/scripts/fanout-check.sh", "claude/skills/plan-v2-engine/references/cold-read.md"]

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 45"
result = "pass"
```

## What changed

- fanout-check.sh: lists flows with `tomlctl flow list`, runs `plan stage --get open_runs` for each other slug (a failure, as for a v1 flow, or an empty list counts as no open run), excludes `docs/flows/<other>` and `.claude/flows/<other>` for those with an open run, prints the excluded slugs on stderr, and now always excludes `.claude/backlog.toml` with its sidecar (previously only with `--exclude`).
- cold-read.md: escalation cut 300 to 2000 characters; the fan-out snapshot line says what is excluded.
