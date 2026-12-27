Status: done — the duplication lens now says where the other copies go on a defect

```toml run-note
files_touched = ["claude/skills/review-lenses/lenses/duplication.md"]

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 53"
result = "pass"
```

## What changed

`claude/skills/review-lenses/lenses/duplication.md`: in the bullets `Count the flow's copies together` and `Count copies already there on a copies-only run`, the instruction to list the other copies in `instances` now applies to a cleanup; on a defect the copies are named in `fix` and their files listed in `fix_files`.
