Status: done — review engine loads v2-dialogue and the survey reads AGENTS.md as the CLAUDE.md fallback

```toml run-note
files_touched = ["claude/skills/review-v2-engine/SKILL.md", "claude/skills/review-v2-engine/references/survey.md", "claude/agents/review-surveyor.md"]

[[checks]]
command = "grep AGENTS.md in review-surveyor.md and survey.md"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"
```

## What changed

- SKILL.md: stage 0 step 1 invokes `v2-dialogue` with the `tomlctl` skill; the capabilities `--require` line gains `review_converted_from` and `review_apply_picks`.
- survey.md: the CONSTRAINTS fence source names AGENTS.md where a directory has no CLAUDE.md; the Haiku sentence mentions both files.
- review-surveyor.md: the Constraints step falls back to AGENTS.md.

The dispatch tests passed, though the v2-dialogue skill itself is another task's.
