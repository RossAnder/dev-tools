Status: done — flow.md now states the error kinds of the review verbs correctly and names the current flag-mutex and id-check files

```toml run-note
files_touched = ["claude/skills/tomlctl/references/flow.md"]

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 224"
result = "pass"
```

## What changed

`claude/skills/tomlctl/references/flow.md`:

- The `validation` row of the error-kind table names `query.rs` for flag-mutex violations and `items/mod.rs` for a malformed id prefix or a row that brings its own `id`.
- The paragraph below the table lists the `tasks` and `backlog` verbs and the review reads `show`, `anchor` and `reproduce-status` as giving `not_found` for an unknown id, and says the writing review verbs refuse one as `validation`.

Both edits use the wording the findings give. The milestone's `reproduce-status` accept check is run by the gate.
