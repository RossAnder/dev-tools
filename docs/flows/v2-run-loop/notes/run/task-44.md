Status: done — gate registered in SUBCOMMANDS; request writes and plan next documented

```toml run-note
files_touched = ["tomlctl/src/cli/types/mod.rs", "claude/skills/tomlctl/references/plan-store.md", "claude/skills/tomlctl/references/plan.md"]

[[checks]]
command = "grep -q '^    \"gate\",$' tomlctl/src/cli/types/mod.rs"
result = "pass"

[[checks]]
command = "grep -q 'request.writes' claude/skills/tomlctl/references/plan-store.md"
result = "pass"

[[checks]]
command = "grep -q 'plan next' claude/skills/tomlctl/references/plan.md"
result = "pass"
```

## What changed

- mod.rs: added "gate" to SUBCOMMANDS.
- plan-store.md: added the `writes` row (path, from, ruling, by, reason) to the `[[request]]` key table.
- plan.md: the intro and the contents now name `plan next`, linking plan-engine.md.

The capabilities tests are gate-run and were not run; no compile check was run, since the edit only adds an entry to a string array.
