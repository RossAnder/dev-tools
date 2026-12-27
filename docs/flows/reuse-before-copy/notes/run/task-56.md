Status: done — the milestone report now reads attempts by milestone, so runs from an earlier session are included

```toml run-note
files_touched = ["claude/skills/implement-engine/references/report.md"]

[[provides]]
symbol = "The needs_human report"
path = "claude/skills/implement-engine/references/report.md"
use = "gather the deviations and provides entries the report names"
changed = "attempts are read per milestone committed or launched, not per run_id of this invocation, and a task's newest attempt is used"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 56"
result = "pass"
```

## What changed

`claude/skills/implement-engine/references/report.md`: the fenced attempt listing filters on `milestone=<id>` instead of `run_id=<run_id>`, and the paragraph after the block says to make the call once per milestone this invocation committed or launched, earlier sessions' runs included, using a task's newest attempt.

The `reproduce-status` accept check is run by the gate, not here.

The row was marked in-progress after the edit rather than before it.
