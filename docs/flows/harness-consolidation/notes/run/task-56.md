Status: done — the flow group keeps only active, list, resolve, doctor and tracking; init survives as plan open's internal.

```toml run-note
files_touched = [
  "tomlctl/src/flow/envelope.rs",
  "tomlctl/src/flow/find_plans.rs",
  "tomlctl/src/flow/stale.rs",
  "tomlctl/src/flow/ensure_artifact.rs",
  "tomlctl/src/flow/render_progress_log.rs",
  "tomlctl/src/flow/record.rs",
  "tomlctl/src/flow/record_schema.rs",
  "tomlctl/src/flow/artifacts.rs",
  "tomlctl/src/flow/record_path.rs",
  "tomlctl/src/flow/mod.rs",
  "tomlctl/src/flow/dispatch.rs",
  "tomlctl/src/flow/doctor.rs",
  "tomlctl/src/flow/resolve.rs",
  "tomlctl/src/flow/init.rs",
  "tomlctl/src/flow/active.rs",
  "tomlctl/src/cli/types/flow.rs",
  "tomlctl/src/io.rs",
  "tomlctl/src/time.rs",
  "tomlctl/src/capabilities.rs",
  "tomlctl/tests/flow_doctor.rs",
  "tomlctl/tests/flow_resolve.rs",
  "tomlctl/src/cli/dispatch/tests/lint.rs",
  "tomlctl/tests/plan_open.rs",
  "tomlctl/src/flow/schema.rs",
  "tomlctl/tests/flow_path_seam.rs",
  "tomlctl/tests/it.rs",
  "claude/skills/tomlctl/SKILL.md",
  "claude/skills/tomlctl/references/flow.md",
]

[[deviations]]
what = "plan open's context.toml seed no longer writes the [tasks] counters or the [artifacts] table; it keeps slug, plan_path, status, created, updated, an optional branch and scope"
why = "artifacts.rs had to go, and nothing v2 reads either table: resolve no longer emits artifacts, and doctor no longer checks them or the counters. Writing v1 artifact paths into new flows would keep v1 data alive. Easy to undo if the migration wants them"
means = "init trimmed to plan open's internal with no execution-record seeding"

[[deviations]]
what = "resolve also drops its --json no-op flag. Its envelope loses artifacts, plan_path and stale, and step 3 now matches only binding.branch"
why = "the action limits resolve to --flow, --branch and --path. No harness caller passes --json, and the review engine reads only resolved and slug"
means = "resolve trimmed to --flow, --branch and --path"

[[deviations]]
what = "doctor gains a context-parses check, and plan-sidecar now appears whenever plan.toml exists instead of when tasks.toml reads as a v2 store"
why = "an unparseable context.toml used to fail through artifacts-canonical, which is gone, and the new check keeps that failure. Gating plan-sidecar on the file itself drops doctor's call into tasks::is_v2_flow"
means = "doctor trimmed to the slug, context, registry and v2 store checks"

[[deviations]]
what = "record_path.rs keeps only execution_record_path. flow_execution_record_path and execution_record_seed went with their only callers, and is_tdd_subflow_slug went with the gone /tdd command"
why = "otherwise they would have been dead code"
means = "Keep flow/record_path.rs and its re-export"

[[tangential]]
kind = "debt"
area = "tomlctl/src/integrity.rs"
summary = "IntegrityOpts.strict is never read now that flow ensure-artifact is gone (dead_code warning)"
why = "a sibling row holds integrity.rs; that cut, or the integrity refresh cut, should drop the field"

[[tangential]]
kind = "debt"
area = "tomlctl/src/tasks/mod.rs"
summary = "tasks::context_plan_path, context_plan_path_in and import_plan::resolve_context_plan_path_in are now unused (dead_code warnings); resolve and doctor were their callers"
why = "row 57's tasks cut should delete them along with tasks::markdown"

[[tangential]]
kind = "debt"
area = "tomlctl/src/store_guard.rs"
summary = "the ExecutionRecord guard message still says `flow record` owns the record, but that verb is gone"
why = "it points users at a verb that no longer exists; the execution-record cut should reword or drop it"

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 56"
result = "pass"
```

## What changed

- **Cut verbs.** `flow envelope`, `find-plans`, `stale`, `ensure-artifact`, `render-progress-log`, `record` and `init` are gone from `cli/types/flow.rs` and `flow/dispatch.rs`. Their modules are deleted, along with `record_schema.rs` and `artifacts.rs`. Also gone: the `EnvelopeOp` and `ArtifactKind` types and the two `flow envelope build` vocabulary rows in `capabilities.rs`.
- **init.rs** now holds only what `plan open` and `plan close` use: `validate_slug`, `init_flow` (same signature, returns only `created`), `bootstrap_plan_store` and `deregister`. It writes no execution record.
- **resolve.rs** has five steps: explicit flag, scope glob, registry branch binding, latest registry entry, branch match. The plan-path step, the markdown task-section scan, the staleness logic, the artifacts projection and the worktree matching are all gone. `tasks::markdown` is no longer referenced. `active.rs` lost `WorktreeQuery`, and `schema.rs` (granted) lost `Binding::worktree_path`.
- **doctor.rs** now runs these checks: context-exists, context-parses, the context, tasks and plan sidecars, the registry check and the gitignore check. The `--fix` repairs are sidecar-refresh, active-prune and active-worktree-relative. The artifacts, plan-path, tasks-exists and counter checks and the `[artifacts].tasks` backfill are gone.
- **time.rs** lost `parse_iso_to_date` and `ParseDateError`, whose only users were stale and resolve. **io.rs** only had stale comments changed.
- **Tests.** `flow_resolve.rs` and `flow_doctor.rs` were rewritten for the trimmed surface, including a new test that the cut resolve flags are refused. Under request Q5 (all seven items granted): the two `lint.rs` fixtures now use `flow active add` and `backlog add-many` instead of the cut `flow init` and `items add-many`. `plan_open.rs`'s foreign-plan test now writes its context and registry directly. `flow_path_seam.rs` was deleted and its `mod` line removed from `it.rs`, since every test in it covered cut logic.
- **Docs (granted).** The `SKILL.md` resolve row now lists only `--flow`, `--path` and `--branch`. In `flow.md`, the `resolve --worktree` bullet, the `artifacts-tasks-backfill` fix row and the execution record in the doctor sidecar line are gone.

The task check passes on its last call. The lib build still emits dead-code warnings for files that sibling rows hold (`integrity.rs`, `tasks/mod.rs`, `tasks/import_plan.rs`), listed above under tangential. `tests/fixtures/review_replay/u3/tracked.txt` still lists `tomlctl/tests/flow_path_seam.rs`; it is a recorded file listing, so I left it.
