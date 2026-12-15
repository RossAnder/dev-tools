Status: done — four reference lines corrected to match the binary and engine

```toml run-note
files_touched = ["claude/skills/tomlctl/SKILL.md", "claude/skills/tomlctl/references/backlog.md", "claude/skills/tomlctl/references/plan-milestone.md", "claude/skills/implement-engine/references/gate.md"]

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 78"
result = "pass"
```

## What changed
- SKILL.md: the `tomlctl plan` Quick Reference row now lists `task-check`, `progress`, `drain` and `close` in the README synopsis order.
- backlog.md: the `--json` row now says a wrong-typed field is `kind=validation` and an unknown `related`, `duplicate_of` or `supersedes` id is `kind=not_found` (checked against tomlctl/src/backlog/add.rs).
- plan-milestone.md: the drop section now says each milestone whose `after` names the dropped one gains the dropped one's earlier-stored prerequisites, with a `[[changes]]` row each on an audited store (matches tomlctl/src/plan/drop.rs, `hand_on`).
- gate.md: the Held commands bullet notes that after a narrow run the held form carries `--narrow` and omits a never-run external command, and sends that case to gate-fix.md, "An external command not yet run".

The code agreed with the detail everywhere.
