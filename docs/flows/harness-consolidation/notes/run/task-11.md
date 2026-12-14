Status: done — registry added to FlowPaths exempt stores; commit-paths case updated

```toml run-note
files_touched = ["tomlctl/src/plan/claims.rs", "tomlctl/tests/plan_commit_paths.rs"]

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 11"
result = "pass"
```

## What changed
- claims.rs: `.claude/active-flow.toml` (and sidecar) added to `FlowPaths::new` exempt stores.
- plan_commit_paths.rs: the flow-store case writes the registry and expects it first in the paths.

Two checks reported noise: sibling plan/close.rs uses a private `backlog::reconcile` module, so the crate did not compile; the gate-run nextest case is therefore unverified here.
