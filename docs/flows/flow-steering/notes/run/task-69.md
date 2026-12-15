Status: done — the flow list names the registry and its sidecar only once the flow is closed, and finish.md drops the manual step

```toml run-note
files_touched = [
  "tomlctl/src/plan/commit_paths.rs",
  "tomlctl/tests/plan_commit_paths.rs",
  "claude/skills/implement-engine/references/finish.md",
  "claude/skills/tomlctl/references/plan-engine.md",
]

[[deviations]]
what = "The code change removes the registry from an open flow's list, rather than adding it to a closed flow's, and an existing test's expected list lost the registry and its sidecar"
why = "The detail is stale: FlowPaths::new in tomlctl/src/plan/claims.rs already puts the registry in exempt_stores, which flow_scope reads, so the list held it for every flow, open or closed. The outcome and the constraint still needed the closed-only rule"
means = "the detail's statement that flow_scope covers no registry"

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 69"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^plan_commit_paths::flow_lists_the_stores/)'"
result = "pass"
```

## What changed

- `tomlctl/src/plan/commit_paths.rs`: `flow_scope` now reads the flow's `context.toml` and drops the registry and its sidecar unless the status is `complete`. A flow with no `context.toml` counts as open; one that does not parse is an error. The `ignored` list, which the run report also reads, follows the same rule.
- `tomlctl/tests/plan_commit_paths.rs`: a new test covers an open flow, a closed flow and a closed flow with nothing changed. The existing test of the flow list, whose fixture is an open flow with a changed registry, now expects the registry to be left out.
- `claude/skills/implement-engine/references/finish.md`: the step that added the registry to the path file by hand is gone, and the description of the list names the registry for a closed flow.
- `claude/skills/tomlctl/references/plan-engine.md`: the `paths` row states the rule, changed in place; the file is still 600 lines.

## Notes

The backlog item this closes says the verb never lists the registry. The code has listed it since commit 1b23a823, which added `plan close`, so that defect did not exist as described. The one that did was the reverse: an open flow's commit could pick up another flow's registry change.

The filter is in `commit_paths.rs` and not in `FlowPaths`, because the lane check also reads `exempt_stores` and must go on exempting the registry for an open flow.

A registry change made while the flow is open is now left uncommitted by the flow-store commit. The approval commit and run-milestone's own registry commit both name the registry themselves, so neither depends on this list.
