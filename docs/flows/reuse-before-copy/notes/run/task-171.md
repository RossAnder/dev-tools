Status: done — the README and reference pages now describe the eight behaviours as the binary has them

```toml run-note
files_touched = ["tomlctl/README.md", "claude/skills/tomlctl/references/plan.md", "claude/skills/tomlctl/references/backlog-recipes.md", "claude/skills/tomlctl/references/write.md", "claude/skills/tomlctl/references/capabilities.md", "claude/skills/tomlctl/references/backlog.md", "tomlctl/src/backlog/evidence.rs"]

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 171"
result = "pass"
```

## What changed

- `plan.md`: reading `ok` is `--get ok`, linked to output options.
- `backlog-recipes.md`: the sentence limiting `--select` beside `--template` is gone.
- `write.md`, `capabilities.md`: `--dry-run` is limited to the verbs whose flag table lists it.
- `backlog.md`: ids widen to 16 hex; the evidence audit reads all four prose fields.
- `capabilities.md`, `README.md`: apply picks are recorded by `review triage --picks`.
- `README.md`: the audit defaults, the `question` tier, the `relaxed_refusals` row, and a link to Id derivation in place of the copied widening rule.
- `evidence.rs`: one comment.
