Status: done — the verifier body and description now cover plan-run batches

```toml run-note
files_touched = ["claude/agents/review-verifier.md"]

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 228"
result = "pass"
```

## What changed

`claude/agents/review-verifier.md`: the batch paragraph is retitled `**Batches.**` and gains one sentence on plan-run defect and reverify batches. The frontmatter description now says "a batch from one cell or a plan reverify".
