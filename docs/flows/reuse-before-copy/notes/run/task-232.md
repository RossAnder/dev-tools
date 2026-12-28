Status: done — the inputs contract now names the /implement release beside retiring an unneeded question

```toml run-note
files_touched = ["claude/skills/flow-contract-user-inputs/SKILL.md"]

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 232"
result = "pass"
```

## What changed

`claude/skills/flow-contract-user-inputs/SKILL.md`, section "Posting a question": replaced the sentence that called retiring an unneeded question the one case where a carrier handles a `question`. It now also names the `/implement` orchestrator's release of a `plan` question (the `implement-engine` skill's `references/questions.md`, "Releasing a question"), and says a carrier handles a `question` in no other case.
