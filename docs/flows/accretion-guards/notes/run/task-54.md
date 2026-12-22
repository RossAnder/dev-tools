Status: done — backlog-clear's pre-flight fallback no longer walks a relative path through a linked skill directory

```toml run-note
files_touched = ["claude/skills/backlog-clear/SKILL.md", "claude/commands/backlog-clear.md"]

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 54"
result = "pass"
```

## What changed

- `claude/skills/backlog-clear/SKILL.md`, Step 0: the fallback now covers both a missing skill tool and a harness that does not list `flow-preflight`. It resolves the skill's own directory to its link target and reads `claude/skills/flow-preflight/SKILL.md` in that checkout.
- `claude/commands/backlog-clear.md`, closing Codex paragraph: says `flow-preflight` is linked into `~/.codex/skills` beside `backlog-clear`.

The second sentence records the setup the finding asks for. This task did not create or verify a `flow-preflight` junction on a Codex install.
