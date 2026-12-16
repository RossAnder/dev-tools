Status: done — five features added, tomlctl bumped to 0.34.0

```toml run-note
files_touched = ["tomlctl/src/cli/types/mod.rs","tomlctl/tests/capabilities.rs","tomlctl/README.md","tomlctl/Cargo.toml","Cargo.lock","claude/skills/tomlctl/references/capabilities.md"]

[[checks]]
command = "tomlctl plan task-check --slug trustworthy-flow-runs --task 20"
result = "pass"
```

## What changed
Added gate_standing, handover_review_edits, ui_describe, relative_transcripts and audit_read_paths to FEATURES and the capabilities test list; version 0.34.0 in Cargo.toml, Cargo.lock (tomlctl entry only), the test pin, and the README sample; feature rows added to the README table and capabilities.md. Feature descriptions are written from the task's intent; the earlier tasks' exact wording was not checked.
