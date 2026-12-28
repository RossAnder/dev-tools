Status: done — three lines of the apply engine's page corrected

```toml run-note
files_touched = ["claude/skills/apply-engine/SKILL.md"]

[[reuse]]
need = "say what becomes of a dropped milestone"
found = "claude/skills/tomlctl/references/plan-milestone.md plan milestone drop"
did = "called"

[[reuse]]
need = "say when the engine goes on to the next milestone"
found = "claude/skills/implement-engine/references/finish.md Next"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 182"
result = "pass"
```

## What changed

`claude/skills/apply-engine/SKILL.md`:

- Rule 2 says a milestone once added keeps its id and record even when it is dropped.
- Step 9 sends the reader to finish.md, "Next", for when the engine goes on and when it ends.
- The brief's Intent bullet gives the `review show` command with `--for orchestrator`.
