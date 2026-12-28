Status: done — the reads of a review's copies now print every site a finding names

```toml run-note
files_touched = ["claude/skills/implement-engine/references/area-cleanup.md", "claude/skills/implement-engine/references/duplicate-check.md"]

[[deviations]]
what = "the second command carries no status filter and lists every finding not superseded; its statuses are read by id from the first command"
why = "the implementer role prints no status field, so the status filter matched no finding (granted as request Q14, item c1)"
means = "the second command with --where-in status=open,scheduled,dismissed,deferred,backlogged"

[[provides]]
symbol = "area-cleanup.md section 3, the reads of a review's findings"
path = "claude/skills/implement-engine/references/area-cleanup.md"
use = "list the duplication findings of a flow's review store with their status and every site they name"
changed = "three reads in place of two; instances now come from the second"

[[reuse]]
need = "the sites each duplication finding names"
found = "claude/skills/implement-engine/references/area-cleanup.md section 3"
did = "extended"

[[tangential]]
kind = "defect"
area = "tomlctl/src/review/query.rs"
summary = "review list with --where-in on a field the --for role does not print returns an empty findings list, while count still reports every row the flag filters kept"
why = "an empty result reads as no such findings"
proposal = "refuse a filter on a field the role does not project, or filter before projecting and count afterwards"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 144"
result = "pass"
```

## What changed

- `claude/skills/implement-engine/references/area-cleanup.md`, section 3: `instances` is out of the first command's `--select`; a second `review list --for implementer` command prints the sites; one sentence says to take each status by id from the first; "Skip both reads" now says all three.
- `claude/skills/implement-engine/references/duplicate-check.md`, section 1: "the two reads" is now "the three reads".

Each of the three commands was run over this flow. The second prints an `instances` list for F167 and F457, and the first prints their status.

Request Q14, item c1 (means): granted.
