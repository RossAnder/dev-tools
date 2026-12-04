Status: done — rule 1 now counts the leave-it option toward the four-option cap

```toml run-note
files_touched = ["claude/skills/v2-dialogue/SKILL.md"]

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"
```

## What changed

`claude/skills/v2-dialogue/SKILL.md`, Questions rule 1: the leave-it bullet now reads "one of them a safe leave-it option ... so at most three others sit beside it", matching rule 8 and the question-guard cap of four. The dispatch tests pass (56).
