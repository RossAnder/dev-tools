Status: done — agent-waves.md now knows a refused launch by `errors` ending `no agent launched`

```toml run-note
files_touched = ["claude/skills/review-engine/references/agent-waves.md"]

[[reuse]]
need = "words that identify a refused launch in the returned index"
found = "claude/workflows/review-pipeline.js, the `no agent launched` ending of each refusal"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 240"
result = "pass"
```

## What changed

`claude/skills/review-engine/references/agent-waves.md`, under "When the fallback fires": the last bullet now names an index whose `errors` end `no agent launched`, in place of `args missing …`. Both refusal paths in `claude/workflows/review-pipeline.js` add those words last.
