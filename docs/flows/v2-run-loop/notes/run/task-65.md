Status: done — escalation line and w<k> request item form documented in report.md; drain.md names the line

```toml run-note
files_touched = ["claude/skills/implement-v2-engine/references/report.md", "claude/skills/implement-v2-engine/references/drain.md"]

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"
```

## What changed

report.md: the `reconcile` row now also covers `task <n> escalated: <text>` (needs_person true when routed to needs_human, false otherwise); the Needs you reconcile row and the For the record paragraph mention escalations; the request row's item form is `<p\|c\|w><k>`. drain.md step 2's last sentence names the escalation line. Task 61 is done; run_report.rs still has no escalation kind, so the reconcile form holds.
