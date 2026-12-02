Status: done — Project constraints step now passes --constraint on the review schedule call

```toml run-note
files_touched = ["claude/skills/apply-v2-engine/SKILL.md"]

[[checks]]
command = "grep -q -- '--constraint' claude/skills/apply-v2-engine/SKILL.md"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"
```

## What changed

`claude/skills/apply-v2-engine/SKILL.md`, step 6 "Project constraints": replaced the read, merge and `tasks update --ndjson` rewrite with a `--dry-run` pass to read each proposed task's files, then `--constraint '<glob>=<rule (source)>'` flags on the real call. CLAUDE.md or AGENTS.md are both named.
