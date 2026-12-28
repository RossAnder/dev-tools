Status: done — the reproduce checker's prompt leaves `gone` to the checker's Reproduce check

```toml run-note
files_touched = ["claude/workflows/review-pipeline.js"]

[[reuse]]
need = "when a checker may call a fixed finding gone"
found = "claude/agents/review-checker.md Reproduce check"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 201"
result = "pass"
```

## What changed

`claude/workflows/review-pipeline.js`: in the reproduce checker's prompt, the judging sentence now has the checker judge each finding as its **Reproduce check** says and states no test of its own. The ids, task mapping, store, payload, keys and return are unchanged.

`claude/agents/review-checker.md` is unchanged. `SCRIPT_VERSION` is unchanged: neither the script's comment nor a test asks for a bump.
