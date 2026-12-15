Status: done — stale ignore rules, comments and exemption cleared; xtask clippy warnings fixed

```toml run-note
files_touched = [".gitignore", ".gitattributes", "scripts/doc-diff-gate.sh", "claude/commands/test-bootstrap.md", "xtask/src/migrate/classify.rs", "xtask/tests/migrate.rs"]

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 116"
result = "pass"
```

## What changed
- .gitignore: removed the SQLite block and the premerge rule.
- .gitattributes: comment now names .claude/review/ and files directly under .claude/.
- doc-diff-gate.sh: EXCLUDE_RE and its comment exempt docs/flows/.
- test-bootstrap.md: dropped "or execution-record".
- classify.rs: collapsed the nested if (let chain).
- tests/migrate.rs: `std::slice::from_ref(&backup)` in place of `[backup.clone()]`.
