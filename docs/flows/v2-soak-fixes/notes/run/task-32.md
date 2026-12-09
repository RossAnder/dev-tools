Status: done — plan progress and plan drain land, the feed refreshes on status writes, implement runs and drain requests, and gate-list writes the list header

```toml run-note
files_touched = [
  "tomlctl/src/plan/progress.rs",
  "tomlctl/src/plan/mod.rs",
  "tomlctl/src/plan/dispatch.rs",
  "tomlctl/src/cli/types/plan.rs",
  "tomlctl/src/tasks/update.rs",
  "tomlctl/src/plan/records.rs",
  "tomlctl/src/plan/gate/run_dir.rs",
  "tomlctl/src/gate/run_dir.rs",
  "tomlctl/src/plan/emit.rs",
  "tomlctl/tests/plan_progress.rs",
  "tomlctl/tests/it.rs",
  "tomlctl/tests/output_options.rs",
  "claude/skills/tomlctl/references/plan-progress.md",
  "claude/skills/tomlctl/SKILL.md",
]

[[deviations]]
what = "The list header is written through emit.rs's RunDirCall, which calls a new plan::gate::run_dir::write_headed; write keeps its signature and delegates with no header"
why = "list.toml is written by run_dir::write, reached only from emit.rs and task_check.rs, not by prepare; task_check.rs is a sibling's file, so write's signature could not change. emit.rs was granted by request Q11"
means = "detail: add the three keys in plan/gate/run_dir.rs prepare through the gate::run_dir list writer"

[[deviations]]
what = "The header's round is n+1 for --narrow n and --after-round n, and with neither the latest round plan.toml records for the milestone (0 before any); scope is full or narrow"
why = "this matches the engine's gate-<id>-<round>-<k> naming in gate-fix.md and GateRound's round meaning; the design does not say how the round is computed"
means = ""

[[deviations]]
what = "plan run abandon of an implement: step also refreshes the feed, besides start and finish"
why = "abandon closes the run too, so without it the feed would keep reading running"
means = ""

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 32"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/output_options::every_case_honours_the_output_options::plan/) | test(/^plan_progress::/)'"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^plan_emit::/) | test(/gate::run_dir::/)'"
result = "pass"
```

## What changed

- `tomlctl/src/plan/progress.rs` (new): `plan progress` computes the milestone feed (schema/kind/state/pid/updated_at/started_at envelope plus slug, milestone, run_id, drain, counts, tasks, gate), writes `.implement-v2-runs/<slug>/progress.json` and prints the same object. `plan drain` handles `--request [--by]`, `--clear`, or neither to read. `drain.json` is `{requested_at, by}`. `refresh_or_warn` and `refresh_for_store` rewrite the feed and only warn on stderr when they fail. The milestone comes from the open `implement:` run, or from the latest one that ran when none is open. The state follows the constraint: draining, running, done, otherwise stopped. The gate field reads the newest `gate-<m>-<n>-<k>` directory whose `list.toml` has this milestone's header. Directories with `-base-` in the name never match the pattern, and `checks/` is never read.
- `tomlctl/src/gate/run_dir.rs`: `List` gains `header: Option<ListHeader>` (milestone, round, scope). The writer puts it at the top of the file, `read_list` reads it back, and there is a new light `read_header`. All three keys must be present or all absent. The round-trip test now covers the header.
- `tomlctl/src/plan/gate/run_dir.rs`: new `write_headed`. `write` delegates to it with no header.
- `tomlctl/src/plan/emit.rs` (granted, Q11 p1: granted): `gate-list --run-dir` writes the header through `write_headed`, using `list_round` to work out the round.
- `tomlctl/src/tasks/update.rs`: after a real write on a v2 flow that moved any row's `status`, the feed is refreshed.
- `tomlctl/src/plan/records.rs`: `run start`, `finish` and `abandon` of an `implement:` step refresh the feed.
- CLI: `PlanOp::Progress` and `PlanOp::Drain`, with their args, in `cli/types/plan.rs`; dispatch and `mod.rs` wired up.
- Tests: `tests/plan_progress.rs` (six tests), its module line in `it.rs` (a sibling also holds `it.rs`; mine is a one-line insert), and three new `output_options.rs` cases. A drain write prints through `print_json_compact`, so a failed `--get` only warns, as the write contract requires.
- Docs: `references/plan-progress.md`, listed under References in the tomlctl SKILL.md.

Request Q11: p1 `tomlctl/src/plan/emit.rs` granted. emit.rs needs adding to this task's `files`.

While the run was going, an `output_options::...::core` failure showed up once. It passed on a narrow rerun, so it came from a sibling's in-flight state.
