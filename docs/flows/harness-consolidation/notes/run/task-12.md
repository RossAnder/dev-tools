Status: done — is_closed now true for complete only; tests and help text updated

```toml run-note
files_touched = ["tomlctl/src/backlog/target.rs","tomlctl/src/backlog/triage.rs","glimpse/src/flows.rs","tomlctl/src/backlog/reconcile.rs","tomlctl/tests/backlog_reconcile.rs","tomlctl/src/cli/types/backlog.rs"]

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 12"
result = "pass"
```

## What changed
Target::is_closed matches complete only; the target test dropped its review flow; triage, reconcile and backlog_reconcile tests seed complete instead of review (messages updated); glimpse test fixtures use complete; the --allow-closed help says `complete`. The task check's one noise item is a compile error in tomlctl/src/flow/doctor.rs, a sibling's in-flight edit.
