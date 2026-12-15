Status: done — eight features advertised, tomlctl at 0.32.0

```toml run-note
files_touched = ["tomlctl/src/cli/types/mod.rs", "tomlctl/src/capabilities.rs", "tomlctl/README.md", "claude/skills/tomlctl/references/capabilities.md", "tomlctl/tests/capabilities.rs", "tomlctl/Cargo.toml", "Cargo.lock"]

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 17"
result = "pass"
```

## What changed
- `mod.rs`: eight feature names appended, one per line.
- `capabilities.rs`: dropped the private kinds copy; the three kind entries use `schema::ROW_KINDS`.
- `tests/capabilities.rs`: expected list gains the eight names.
- `README.md` and `references/capabilities.md`: rows for the eight features; README example version, backlog synopsis (list, seen, triage) and fingerprint paragraph updated.
- `Cargo.toml` and `Cargo.lock`: 0.32.0.
- `lib.rs` was edited by another task already; left alone.
