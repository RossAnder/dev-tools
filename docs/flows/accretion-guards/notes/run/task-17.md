Status: done — both test signals carry the line measure

```toml run-note
files_touched = ["claude/skills/review-lenses/vocabulary.toml"]

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 17"
result = "pass"
```

## What changed

`claude/skills/review-lenses/vocabulary.toml`: `[signals.test-growth.detect]` and `[signals.test-ratio-high.detect]` each gained `test_lines = { per_kloc_source = 1000 }` after the threshold line, and each signal's `meaning` gained one clause for the line measure, placed after the declaration measure and before the colon. Nothing else changed.
