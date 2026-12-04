Status: done — Re-entry moved to references/reentry.md; SKILL.md keeps a short section

```toml run-note
files_touched = ["claude/skills/implement-v2-engine/SKILL.md", "claude/skills/implement-v2-engine/references/reentry.md"]

[[checks]]
command = "test -f claude/skills/implement-v2-engine/references/reentry.md && grep -q 'reentry.md' claude/skills/implement-v2-engine/SKILL.md"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"
```

## What changed

- reentry.md holds the old Re-entry section (plan next intro, both index tables, all subsections) verbatim; only links changed (references/ prefix dropped, the tomlctl link made `../../tomlctl/...`).
- SKILL.md's Re-entry section is now a short paragraph running `tomlctl plan next` and pointing to reentry.md. The steps table row for re-entry settling and the references list now link reentry.md. The file stayed CRLF.
- The step index (step name to reference) moved into reentry.md with the rest, so a run with no `settle` entry still reads it when it needs that map; the SKILL.md steps table already names each step's reference.
