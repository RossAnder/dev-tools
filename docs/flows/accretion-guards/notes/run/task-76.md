Status: done — a converted finding's route is stated only in the routing rules of review.md

```toml run-note
files_touched = [
  "claude/skills/tomlctl/references/review-dispositions.md",
  "claude/skills/review-engine/references/triage-and-close.md",
  "claude/skills/review-engine/references/agent-waves.md",
]

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 76"
result = "pass"
```

## What changed

- `review-dispositions.md`: the `--convert` sentence now links to the routing rules of `review.md` in place of naming each route.
- `triage-and-close.md`, "Convert": dropped the clause saying the replacement is never routed to the checker.
- `agent-waves.md`, "One-row verify": the converted-row sentence now says only how the verifier judges it.
- `review.md`: unchanged, its routing bullet already holds the statement.
