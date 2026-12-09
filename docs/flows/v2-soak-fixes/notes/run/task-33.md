Status: done — approve, commit-paths, report, stage and the gates config read the tracking mode and work in local mode

```toml run-note
files_touched = [
  "tomlctl/src/plan/approve.rs",
  "tomlctl/src/plan/commit_paths.rs",
  "tomlctl/src/plan/run_report.rs",
  "tomlctl/src/plan/stage.rs",
  "tomlctl/src/gates_config.rs",
  "tomlctl/tests/plan_run_records.rs",
  "tomlctl/tests/plan_approve.rs",
  "tomlctl/tests/plan_commit_paths.rs",
  "tomlctl/tests/plan_stage.rs",
  "claude/skills/tomlctl/references/plan.md",
  "claude/skills/tomlctl/references/plan-run.md",
  "claude/skills/tomlctl/references/plan-engine.md",
  "claude/skills/tomlctl/references/gates-config.md",
]

[[deviations]]
what = "plan run report maps a git-config `tracked` mode to no ignored entries, the same as the legacy flowStoresTracked=true key; unset keeps every entry; local drops only paths under the exclude block's roots"
why = "the detail says run_report replaces flow_stores_tracked with the mode; flow::tracking::mode already folds the legacy key into Tracked, so tracked mode behaves as the legacy key did"
means = ""

[[deviations]]
what = "plan stage in local mode sets next to `none` and adds a second blocker naming the brief as unrecoverable"
why = "nothing clears a deleted brief once the approval commit never held it (plan open writes nothing on an approved plan and approve --amend refuses brief-missing), so no verb fits as next"
means = ""

[[deviations]]
what = "commit-paths --for flow in local mode also prints an empty `ignored`, not only empty `paths`"
why = "every flow-store path is ignored by design in local mode, so listing them as ignored would only invite reconcile noise"
means = ""

[[deviations]]
what = "gates_config::load_at_head falls back to the working-tree file only when HEAD lacks the file and git check-ignore reports it ignored"
why = "a tracked file is never reported ignored, so a committed config keeps being read from HEAD; the extra git process runs only on the missing-at-HEAD path"
means = ""

[[tangential]]
kind = "debt"
area = "tomlctl/src/plan/run_report.rs"
summary = "run_report's under_exclude_block duplicates gate::run_list's excluded matcher over flow::tracking::PATTERNS"
why = "two copies of the exclude-pattern matcher can drift; a pub(crate) helper in flow::tracking would serve both, but that file was outside this task"

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 33"
result = "pass"
```

## What changed

- `tomlctl/src/plan/approve.rs`: `refuse_uncommitted` drops `!!` (ignored) status lines when `flow::tracking::mode` is `Local`; modified or untracked files are still refused, and tracked or unset mode is unchanged.
- `tomlctl/src/plan/commit_paths.rs`: `--for flow` in local mode prints `{"paths": [], "ignored": [], "mode": "local"}`.
- `tomlctl/src/plan/run_report.rs`: the private `flow_stores_tracked` is gone. `--include ignored` reads the mode: tracked builds nothing, unset builds everything, and local drops entries under the exclude block's roots (`under_exclude_block` over `tracking::PATTERNS`) but keeps an ignored work file.
- `tomlctl/src/plan/stage.rs`: a deleted brief on an approved plan in local mode reports `next = "none"` plus an "unrecoverable" blocker, instead of the `git restore --source <commit>` hint.
- `tomlctl/src/gates_config.rs`: `load_at_head` reads the working tree's `.claude/gates.toml` when HEAD lacks it and git ignores it. A unit test `local_mode_gates_config_reads_an_ignored_file_from_the_working_tree` covers it.
- Tests: `local_mode_approve_*` (plan_approve.rs), `local_mode_commit_paths_*` (plan_commit_paths.rs), `local_mode_report_*` (plan_run_records.rs), `local_mode_stage_*` (plan_stage.rs). The legacy flowStoresTracked tests are untouched and still pass.
- Docs: plan.md (approve's git-status rule), plan-engine.md (stage's brief hint, commit-paths' local output, gate-list's `gates_config` key), plan-run.md (the ignored-entries rule by mode), gates-config.md (Working tree or HEAD).

Request Q12 asked for `claude/skills/tomlctl/references/gates-config.md`. Item p1 was granted by the orchestrator and the file was edited.
