Status: done — the close no longer promises a folder survey on a closed flow

```toml run-note
files_touched = ["claude/skills/review-engine/references/triage-and-close.md"]

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 52"
result = "pass"
```

## What changed

`claude/skills/review-engine/references/triage-and-close.md`, Stage 8: step 5 now says a closed flow has no next pick, so nothing surveys a due folder. The step 7 bullet says what to tell the user on an open flow and on a closed one, naming `/review --copies <folder>` for the latter.
