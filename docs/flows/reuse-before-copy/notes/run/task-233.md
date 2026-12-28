Status: done — the recovery note now says what a halt before and after the CLAUDE.md block leaves

```toml run-note
files_touched = ["claude/commands/test-bootstrap.md"]

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 233"
result = "pass"
```

## What changed

`claude/commands/test-bootstrap.md`, Recovery and reproducibility: the last sentence is replaced with the finding's text. A halt before Phase 5 writes the block re-runs from Phase 1; the re-run guard applies only once the block exists.
