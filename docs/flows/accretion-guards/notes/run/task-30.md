Status: done — the store, finder-key and apply_when lists name the owner store, flow_base and flow_at

```toml run-note
files_touched = [
  "claude/skills/tomlctl/references/output-options.md",
  "claude/skills/tomlctl/references/flow.md",
  "claude/skills/tomlctl/references/write.md",
  "claude/skills/tomlctl/references/review-runs.md",
  "claude/skills/tomlctl/references/review.md",
  "docs/design/review-system.md",
  "tomlctl/src/cli/types/shared.rs",
]

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 30"
result = "pass"
```

## What changed

- `output-options.md`: an `owners list` row after `inputs list`.
- `flow.md`: an `owners list` row in the `--verify-integrity` table, and `owners` in the exclude-block sentence. The file already held an uncommitted paragraph about refreshing the exclude block when this task started; it is left as found.
- `write.md`: `owners` in the verb-group list and the stamping sentence, and an owned-stores row.
- `review-runs.md`: `.claude/owners.toml` among the flow's own records.
- `review.md`: the `finder` row says every cell but the context-free one carries `flow_base` on a flow's store, linking the Bounds section.
- `review-system.md`: `flow_at` in the lens row, in Selection order and in Activation tiers.
- `shared.rs`: `owners` in the `--raw-store` help, and `owners list` in both doc comments that list the `--strict-read` defaulting reads.

The `owners list` header (`path`) and the `flow_at` order match `owners.md` and the `review-lenses` skill.
