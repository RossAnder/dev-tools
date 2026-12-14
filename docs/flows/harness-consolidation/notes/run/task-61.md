Status: done — backlog promotion targets are a flow slug or `external:` only, reconcile has no render duty, and the backlog references name no cut verb

```toml run-note
files_touched = [
  "tomlctl/src/backlog/target.rs",
  "tomlctl/src/backlog/triage.rs",
  "tomlctl/src/backlog/reconcile.rs",
  "tomlctl/src/cli/types/backlog.rs",
  "tomlctl/tests/backlog_write.rs",
  "tomlctl/tests/backlog_reconcile.rs",
  "claude/skills/tomlctl/references/backlog.md",
  "claude/skills/tomlctl/references/backlog-reconcile.md",
  "claude/skills/tomlctl/references/backlog-edit.md",
  "claude/skills/tomlctl/references/backlog-recipes.md",
  "tomlctl/src/backlog/mod.rs",
  "tomlctl/src/backlog/schema.rs",
  "tomlctl/src/backlog/compact.rs",
]

[[deviations]]
what = "Also edited tomlctl/src/backlog/mod.rs, schema.rs and compact.rs (comment-only) under granted request Q4"
why = "The accept check's rg over all of tomlctl/src/backlog matched `items add` in doc comments of those three files"
means = "files list"

[[deviations]]
what = "A plan path that a flow binds no longer resolves to that flow's slug; it resolves to Unknown, so triage refuses it (not_found) and reconcile buckets an existing row stored under it as dangling"
why = "The outcome makes targets a flow slug or external only. The constraint keeps rows stored under a slug resolving, which they do. The live backlog's promoted rows all name a slug (checked with backlog list --where status=promoted)"
means = "detail"

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 61"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- backlog::target backlog::reconcile backlog::triage"
result = "pass"
```

## What changed

- `tomlctl/src/backlog/target.rs`: `Target` loses its `Plan` variant and the `plan_path` on `Flow`. `Resolver` now indexes only each flow's status by slug and resolves a value to `external:`, a known slug, or `Unknown`. The plan-path normalising and the repo-root join are gone. Tests are rewritten, including one showing that a bound plan path resolves to `Unknown`.
- `tomlctl/src/backlog/reconcile.rs`: drops `render_needed` from the report and the `Target::Plan` arm. An unknown target's reason is now "`<v>` names no flow". Unit tests are updated: a plan-path target dangles, and the flow filter no longer picks up a plan path.
- `tomlctl/src/backlog/triage.rs`: the not-found message is now "no flow `<v>`", and the `--ndjson` promote companion is named "target flow slug or external reference". Tests use slugs, and a bound plan path is now refused with `not_found`.
- `tomlctl/src/cli/types/backlog.rs`: help text for `--to`, `--ndjson`, `--adopt` and `--older-than` no longer mentions plan paths, `tasks render`, `render_needed` or `flow stale`.
- `tomlctl/tests/backlog_write.rs` and `backlog_reconcile.rs`: the plan-path promote test now expects `not_found` and an untouched store. Reconcile asserts that the report has no `render_needed` key, and the dangling reason wording is updated.
- Backlog references: the lumina examples are replaced with neutral `server/...` paths and the `pty-hardening` slug (D8). The `--to` resolution list is cut to external, slug, or anything else. The `render_needed` duty section and its `tasks render` recipe are removed. The `items add|update|apply` and `flow stale` mentions are reworded.
- Comment-only edits in `mod.rs`, `schema.rs` and `compact.rs`, granted by request Q4 (p1, p2, p3 all `granted`).

## Checks

The task check exited 0. Its lint check (workspace clippy) was `noise`: errors only in glimpse files that sibling rows hold (`glimpse/src/surface.rs`, `glimpse/src/view/mod.rs` and others). The first task-check call reported `guidance_lint` failing on `claude/skills/tomlctl/references/flow.md:96`, a sibling's file; it passed on the second call. The `backlog_write` / `backlog_reconcile` nextest accept is left to the gate.
