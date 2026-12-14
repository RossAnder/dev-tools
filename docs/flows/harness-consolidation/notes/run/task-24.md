Status: done — plan rung removed from both baseline checks; tokio provenance sentence reworded

```toml run-note
files_touched = ["claude/skills/review-v2-lenses/checks/lint-baseline.md", "claude/skills/review-v2-lenses/checks/profile-baseline.md", "claude/skills/review-v2-lenses/facets/tokio.md"]

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 24"
result = "pass"
```

## What changed

- lint-baseline.md: deleted the `plan:` discover rung.
- profile-baseline.md: deleted the `plan:` discover rung and the "plan's `bench:` key" source in the Runs prose.
- tokio.md: "the v1 async and concurrency agent" now reads "async and concurrency review".
