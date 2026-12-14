Status: done — replaced the v1-form line in the three methods with a neutral statement

```toml run-note
files_touched = ["claude/skills/review-v2-lenses/methods/sweep.md", "claude/skills/review-v2-lenses/methods/trace.md", "claude/skills/review-v2-lenses/methods/history-idiom.md"]

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 25"
result = "pass"
```

## What changed
In sweep.md, trace.md and history-idiom.md, the sentence naming the v1 form in `research-methods` is now "This entry is the cell's procedure."
