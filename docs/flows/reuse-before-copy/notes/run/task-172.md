Status: done — the tomlctl skill and the inputs contract agree on tracking, release and permissions

```toml run-note
files_touched = [
  "claude/skills/tomlctl/SKILL.md",
  "claude/skills/flow-contract-user-inputs/SKILL.md",
  "claude/skills/tomlctl/references/inputs.md",
]

[[provides]]
symbol = "The store"
path = "claude/skills/flow-contract-user-inputs/SKILL.md"
use = "whether git tracks .claude/inputs.toml, and what a record may therefore hold"
changed = "tracking is the clone's choice, and a record never holds a secret or unpublishable text"

[[provides]]
symbol = "Writers"
path = "claude/skills/flow-contract-user-inputs/SKILL.md"
use = "who may write which inputs verb"
changed = "the /implement orchestrator may also release a plan question with handle"

[[reuse]]
need = "whether git tracks the inputs store"
found = "claude/skills/flow-contract-user-inputs/SKILL.md The store"
did = "extended"

[[reuse]]
need = "the verb that shows the clone's tracking choice"
found = "claude/skills/tomlctl/references/flow.md flow tracking"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 172"
result = "pass"
```

## What changed

- `claude/skills/tomlctl/SKILL.md`: the agents and inputs store rows no longer call either store ignored; the `/`-led value advice names `--set-file` only for verbs that take it; both `--allow-outside` passages say the deny rules refuse the call with no prompt.
- `claude/skills/flow-contract-user-inputs/SKILL.md`: the File bullet leaves tracking to the clone's choice and forbids secrets in records; the `/implement` orchestrator row adds `handle` for releasing a question.
- `claude/skills/tomlctl/references/inputs.md`: the opening line no longer calls the store git-ignored.
