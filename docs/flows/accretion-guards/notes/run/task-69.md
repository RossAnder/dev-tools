Status: done — every converted finding is routed to the verifier (or panel), never the checker

```toml run-note
files_touched = [
  "tomlctl/src/review/triage.rs",
  "tomlctl/tests/review_triage.rs",
  "claude/skills/tomlctl/references/review.md",
  "claude/skills/tomlctl/references/review-dispositions.md",
  "claude/skills/review-engine/references/agent-waves.md",
  "claude/skills/review-engine/references/triage-and-close.md",
]

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 69"
result = "pass"
```

## What changed

- `triage.rs`: `replacement_row` turns a computed `checker` route into `verifier`, leaving `panel`; doc comment updated.
- `escalation.rs`: unchanged. `fix` already sets the verifier route after calling `replacement_row`, for every kind.
- `review_triage.rs`: the converted prose cleanup now expects `verifier`; the verifier-projection test also asserts `edit` and `old`.
- `review.md`, `review-dispositions.md`, `agent-waves.md`, `triage-and-close.md`: state the rule. The "Returns." paragraph now names the `review schema` commands instead of listing fields. The two sentences on converting after a run finished said the named run's catalogue routes the replacement; they now name its depth only.

The task check was run after the last edit only: the reproducer's tests asserted the old route before this task's test edit, so it could not show the failure beforehand.
