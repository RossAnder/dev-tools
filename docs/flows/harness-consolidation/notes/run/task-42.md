Status: done — cut skills, checks and flow-bootstrap deleted; dispatch tests trimmed

```toml run-note
files_touched = ["tomlctl/src/cli/dispatch/tests/finding_classes.rs", "tomlctl/src/cli/dispatch/tests/skills.rs"]

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 42"
result = "pass"
```

## What changed

- Removed with rm -r: fourteen flow-contract skill dirs, the format-contract and break-set-baseline checks, `.claude/skills/adopt-flow-registry` and `.claude/skills/testing-discipline`, and `claude/agents/flow-bootstrap.md`. Three flow-contract skills remain. The orchestrator stages the deletions.
- finding_classes.rs: dropped the two cut skills from PROSE (the formatter then reflowed it).
- skills.rs: deleted `skill_states_the_enforced_contract` and its helpers (quoted, without_spans, field_name, Documented, documented_types, documented_caps). Nothing else used them. The now-unused BTreeMap import is gone.
- The block was removed with a line-range `sed -i` on an LF file, not Edit. An off-by-one removed a doc line, which I restored with Edit.
