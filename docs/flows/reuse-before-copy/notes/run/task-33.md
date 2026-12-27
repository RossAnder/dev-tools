Status: done — the lens words the home rule once, and the duplicates reference links to shared-code.md for the class meanings

```toml run-note
files_touched = ["claude/skills/review-lenses/lenses/duplication.md", "claude/skills/tomlctl/references/plan-duplicates.md"]

[[provides]]
symbol = "Duplication lens, the `owner` probe"
path = "claude/skills/review-lenses/lenses/duplication.md"
use = "where the home of a copy is, for a finder"
changed = "the home no longer follows the kept version, and is never code on its way out"

[[provides]]
symbol = "The block, the `class` row"
path = "claude/skills/tomlctl/references/plan-duplicates.md"
use = "the four allowed class words of a duplicates block"
changed = "their meanings are read from shared-code.md, `Which copies are worth a fix`"

[[reuse]]
need = "what each class of copy means"
found = "claude/skills/implement-engine/references/shared-code.md, Which copies are worth a fix"
did = "called"

[[reuse]]
need = "the rule for the home of a copy, in the lens"
found = "claude/skills/implement-engine/references/shared-code.md, Choosing the home"
did = "copied"
why = "a finder reads the lens and never opens shared-code.md"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 33"
result = "pass"
```

## What changed

- `claude/skills/review-lenses/lenses/duplication.md`: the home rule is now worded only where the finder is told to set `owner`. The copies-only probe and the first edit form refer to that probe. The three copies-only tests are unchanged.
- `claude/skills/tomlctl/references/plan-duplicates.md`: the `class` row keeps the four words and `required`, and links to shared-code.md for their meanings.
- `claude/skills/implement-engine/references/shared-code.md`: not changed, as the task says.
