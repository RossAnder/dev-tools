Status: done — two dead-code marks dropped and the stale comments and page text corrected

```toml run-note
files_touched = [
  "claude/skills/flow-contract-user-inputs/SKILL.md",
  "claude/skills/tomlctl/references/agents.md",
  "claude/skills/tomlctl/references/plan-milestone.md",
  "claude/skills/tomlctl/references/review.md",
  "tomlctl/README.md",
  "tomlctl/src/errors.rs",
  "tomlctl/src/io.rs",
  "tomlctl/src/tasks/schema.rs",
]

[[tangential]]
kind = "debt"
area = "tomlctl/src/io.rs"
summary = "The doc comment of capture_row_id still names compute_add_mutation and compute_add_many_mutation in items.rs, none of which exist; its one caller outside the definition is in items/mod.rs"
why = "a reader is sent to functions and a file that are gone"
proposal = "cut the list of call sites and keep the reason for the empty-string fallback"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 101"
result = "pass"
```

## What changed

- `tomlctl/src/tasks/schema.rs`: the two `allow(dead_code)` marks on the verdict constants are gone.
- `tomlctl/src/io.rs`: the `capture_row_id` comment names `apply_op`; that sentence holds for it.
- `tomlctl/src/errors.rs`: the `Validation` comment names `items_next_id_in`.
- `claude/skills/flow-contract-user-inputs/SKILL.md`: the Shape and Ids bullets name `[id_high_water]`.
- `tomlctl/README.md`: the `id_high_water` row names the inputs store.
- `claude/skills/tomlctl/references/plan-milestone.md`: the `--base-link` row says the repository itself is refused.
- `claude/skills/tomlctl/references/review.md`: the payload sources name the `.toml` record file, and the survey paragraph says which verbs refuse an over-long health window.
- `claude/skills/tomlctl/references/agents.md`: the positional row names the `@<path>` form.
