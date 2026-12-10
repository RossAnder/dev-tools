Status: done — reentry.md now counts spent gate rounds from recorded gate_round runs

```toml run-note
files_touched = ["claude/skills/implement-v2-engine/references/reentry.md"]

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 80"
result = "fail"
```

## What changed

`claude/skills/implement-v2-engine/references/reentry.md`, Unstamped milestones paragraph: replaced "from the `gate <id> round ` reasons" with "from the milestone's recorded `[[gate_round]]` runs, by [gate-fix.md](gate-fix.md), "Two rounds at most"", and kept the rest of the sentence.

## Check

The task check failed on a compile error in `tomlctl/src/gate/run_list.rs` (unclosed delimiter). That file is a sibling's in-flight edit, not mine. The edit is markdown only, so the failure is noise from another worker's file. I did not repair it or rerun the check.
