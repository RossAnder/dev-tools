Verdict: Milestone A can mostly be carried out as written, but 7 points would stop a worker: 4 unactionable (tasks 2, 2, 11, 19) and 3 false premises (tasks 12, 16, 19). Tasks 1, 3–10, 13–15, 17, 18 and 20 can be done as written.

```toml sources
read_at = "1da5f601e6ce5efe1ae63213cc75671b1ef408d5"
dirty = []

[[source]]
path = "tomlctl/src/plan/gate/record.rs"
line = 190
claim = "a full record owes only list::owed_commands; unrun is applied to owed commands alone"

[[source]]
path = "tomlctl/src/plan/gate/list.rs"
line = 106
claim = "owed_commands returns gate_sets(...).commands, which leaves out plan-marked externals (they go to held)"

[[source]]
path = "tomlctl/src/plan/gate/record.rs"
line = 358
claim = "RunDir::unrun stages a not_run row only for an owed command; it cannot see a plan-marked external"

[[source]]
path = "claude/skills/implement-engine/references/gate.md"
line = 22
claim = "plan-marked held rows are not owed by the first record and leave no not_run row"

[[source]]
path = "tomlctl/src/plan/schema.rs"
line = 24
claim = "each newer plan-store key raises the stamp so an older binary refuses the store instead of dropping the key; unknown keys are dropped"

[[source]]
path = "tomlctl/src/plan/schema.rs"
line = 741
claim = "holds_proof_shapes and the graded stamp constants (PROOF_SCHEMA_VERSION = 9) decide the stamp"

[[source]]
path = "claude/skills/tomlctl/references/plan-store.md"
line = 218
claim = "the reference page spells out which keys raise the stamp"

[[source]]
path = "tomlctl/src/gate/run_list.rs"
line = 561
claim = "rerun deduplication by filled text (Runner.reruns, RanRerun) happens in the list runner"

[[source]]
path = "tomlctl/src/gate/run_list.rs"
line = 679
claim = "fill_rerun, then a lookup of self.reruns by the filled text, decides whether a rerun runs again"

[[source]]
path = "tomlctl/src/plan/gate/run_dir.rs"
line = 242
claim = "run_dir writes each TRX entry's own report path into its rerun at list-write time"

[[source]]
path = "tomlctl/src/lib.rs"
line = 22
claim = "gates_config is a top-level module (tomlctl/src/gates_config.rs); there is no tomlctl/src/plan/gates_config.rs"

[[source]]
path = "tomlctl/src/plan/gate/list.rs"
line = 283
claim = "an entry's rerun is resolved here: a declared [[gate]] with no rerun gets None, and only an undeclared suite gets default_rerun"

[[source]]
path = "tomlctl/src/cli/types/plan.rs"
line = 899
claim = "the flag is --clear-ui, not --ui-clear"

[[source]]
path = "xtask/src/migrate/mod.rs"
line = 10
claim = "mod apply; and mod discover; are private to the migrate module"

[[source]]
path = "xtask/src/migrate/apply.rs"
line = 302
claim = "back_up is a private fn that takes migrate's RepoPlan and backs up migrate's own path set"

[[source]]
path = "tomlctl/src/plan/gate/list.rs"
line = 843
claim = "list.rs is_base_failure also requires outcome == Fail; the record.rs copy (record.rs:1081) does not"

[[source]]
path = "tomlctl/src/gate/runner/mod.rs"
line = 466
claim = "flaky_markers counts lines that match any adapter's is_flaky_marker"
```

## Unactionable

1. **Task 2: the `plan` held mark has no row to land on.** The Detail says "RunDir::unrun (record.rs, near line 358) stamps judgement on a --hold row and plan on a plan-marked external left out of a full run". `unrun` is called only on the owed list (record.rs:190-199), and `owed_commands` (list.rs:106-121) returns `gate_sets(...).commands`. Plan-marked externals sit in `sets.held` instead, so `unrun` never sees one and the `plan` stamp can never be written. To make it fire, the worker would have to decide on their own to widen what a full record owes, and that changes `check_complete` and the "commands was empty" path. It would also contradict gate.md:22: "The plan-marked `held` rows are not owed by the first record and leave no such row". That page belongs to task 21 in B. The plan never says whether a full record now stores a `not_run` row for each external, or whether the standing should read externals through `held_passed` with no row. notes/gate-owed.md:35-45 confirms the code as it stands.

2. **Task 2: the new `held` key ignores the plan store's schema stamp.** schema.rs:24-28 sets the rule that every newer key raises the stamp "so that a binary predating those keys refuses the store rather than dropping them". It also says unknown keys are dropped. A stamp-9 binary reading a store with `held = "judgement"` would drop the key, see an empty-source `not_run` row and record the round as `fail`. That is the bug S2 fixes. The task doesn't say whether to add a schema 10 (a constant, a `holds_*_shapes` arm, the stamp tests near schema.rs:2560-2735, and plan-store.md:218), or to accept the silent drop under the capability bump in task 20.

3. **Task 11: the deduplication happens in a file the task doesn't own.** The Detail says: "Compare the rerun with the report path left as a placeholder, run one command, and give each entry the shared result." Comparing, running once and sharing the result all happen in the list runner, at run time: `Runner.reruns` keyed by filled text (gate/run_list.rs:561-577, 679-713). The task owns only `tomlctl/src/plan/gate/run_dir.rs`. That file bakes each entry's own `cN.reports/cN` path into the rerun when the list is written (run_dir.rs:242). It can't compare filled texts, which exist only after `fill_rerun` puts the failed ids in. From run_dir.rs alone the only route is to write the first entry's report path into the later entry's rerun. That leaves the second entry's rerun report in another entry's directory, which `rerun_with_report`'s doc ("so the rerun's passed ids are read from it") argues against. The plan doesn't choose between that and editing run_list.rs.

4. **Task 19: the accept check doesn't run the test file the task creates.** The task adds `xtask/tests/migrate_transcripts.rs`, but the check is `cargo nextest run --manifest-path xtask/Cargo.toml -E 'test(/migrate_transcripts::/)'`. xtask has no lib, so tests in an integration-test file get bare names. Its binary id (`xtask::migrate_transcripts`) is not part of the name `test()` matches. Running `cargo nextest list --manifest-path xtask/Cargo.toml -E 'test(/migrate::/)'` lists only the bin's unit tests (`xtask::bin/xtask migrate::rewrite::tests::…`) and none of the tests in `tests/migrate.rs`. So the check passes only on unit tests inside `src/migrate_transcripts.rs`, or fails with no tests to run. Either way it never runs the integration file. `binary(migrate_transcripts)` would select it.

## False premises

1. **Task 12: wrong path, and the rerun is resolved elsewhere.** The file list names `tomlctl/src/plan/gates_config.rs` (edit), and the Detail says "Read gates_config.rs (near 80-120, 470-530) for where an entry's rerun is resolved". No such file exists. The module is `tomlctl/src/gates_config.rs` (lib.rs:22 `mod gates_config;`), and it only parses the `rerun` key (gates_config.rs:454-456). The rerun is actually resolved in `tomlctl/src/plan/gate/list.rs:283-288`: `Some(gate) => gate.rerun.clone()`, `None if … Suite => default_rerun(...)`. That line is the cause of B-55d0371b. list.rs isn't in task 12's files and is held by tasks 1, 2 and 10. Task 12 needs only 7 and 9, so it has no ordering against task 10. The task's fallback, "request the right path", would trigger as soon as the worker starts.

2. **Task 16: wrong flag name.** It says "--ui-clear also empties ui_describe". The flag is `--clear-ui` (cli/types/plan.rs:899-903, field `clear_ui`; plan-milestone.md:62).

3. **Task 19: the migrate helpers can't be reached from the new module.** It says "reuse migrate's discover::repos and apply::back_up". Both modules are private to `migrate` (`mod apply;`, `mod discover;` at xtask/src/migrate/mod.rs:10,13), so `crate::migrate_transcripts` can't name them. `back_up` is itself a private `fn back_up(plan: &RepoPlan, stamp: &str)` (apply.rs:302). It takes migrate's own `RepoPlan` and copies migrate's own path set (`.claude/flows`, the old review dir, `BACKED_UP_FILES`, discards). Reusing it means editing `xtask/src/migrate/mod.rs` and `apply.rs`, both outside the task's files, whose constraint is "Touch no file outside this task's files".

## Smaller things a worker meets (not counted)

- Task 1, "keeping one is_base_failure": the two copies differ. list.rs:843 also requires `outcome == Fail`; record.rs:1081 does not. The only record.rs call site (record.rs:998) passes only `Fail` rows (record.rs:930-946), so keeping the list.rs version changes nothing. The task doesn't say which copy to keep.
- Task 1: next.rs:17 imports `gate_passed, gate_sets, only_routed_base, stands_for`. Only two of those move, so the import splits between `list` and `verdict`.
- Task 5: `flaky_markers` counts lines (runner/mod.rs:466-470). Once `TRY n PASS` counts as a marker and the existing `^ *FLAKY ` rule still applies, real nextest output for one flaky test gives 2 markers in the refreshed `cargo-nextest.out`. The accept wording "counts one flaky marker" fits only an inline log. This is harmless, because run_list.rs:528 tests `> 0`.
- Task 17 cites "D10 and notes/transcript-paths.md", but D10 is the MTP decision. The binding transcript decision is D11.
- Task 18: `claude_dir_from` has no caller besides `claude_dir`, and `claude_dir` has six callers (pane, setup, presence, hook, state, transcript). "Otherwise remove it" therefore means `claude_dir` has to call tomlctl's helper.
- Task 20: `git log -S 'capabilities_version_matches_cargo_toml' -- tomlctl/tests/capabilities.rs` lists c967ee3c first, and that commit is not a version bump. The last bump, to 0.33.0, is 5c3ce016.

## Check commands

These were run against the present tree. The worker-run forward checks all fail now and would pass once the change is made, so each one discriminates.
- T1 `grep -q 'fn round_outcome' tomlctl/src/plan/gate/verdict.rs && grep -q 'fn none_unrun' …`: exit 2, "No such file or directory" (verdict.rs absent).
- T1 `! grep -qE 'fn (round_outcome|none_unrun|is_base_failure|only_routed_base|held_passed|closing_run|gate_passed)\b' list.rs record.rs`: exit 1. All of them are still defined (list.rs:576-843, record.rs:307/1081/1463).
- T4 `! grep -q 'no verb writes a handover yet' tomlctl/src/review/apply.rs`: exit 1 (apply.rs:594).
- T12 `! grep -qE 'fn (tail|write_ids)\b' tomlctl/src/gate/extract.rs`: exit 1 (extract.rs:42, :77).
- T13 `git check-attr eol tomlctl/tests/fixtures/gate_runner/cargo/nextest.log | grep -q 'eol: lf'`: exit 1, printed `eol: unspecified`.
- T15 `! grep -q 'fn names_tests' tomlctl/src/agents/audit.rs`: exit 1 (audit.rs:327).
- I did not run any `cargo nextest run` accept check. All of them write a build and are run by the gate. The new test names don't exist yet, so they can't run before the change. I ran only `cargo nextest list` on xtask, to settle point 4 above.

Coverage: read the worker view and file list of tasks 1–20; design/direction.md#milestone-a and design/verdict.md (through the views); notes/gate-owed.md and notes/runner-ids.md, which tasks 2, 3 and 5–9 tell the worker to read, as far as needed to check their claims. Checked against code: plan/gate/{list,record,run_dir,mod}.rs, plan/{mod,next,checkpoint,schema,emit,records,milestone}.rs, review/{tier,apply}.rs, gate/{run_list,run,reap,os_unix,extract}.rs, gate/runner/{mod,cargo,python,dotnet,js,report}.rs, gates_config.rs, agents/{record,correlate,audit}.rs, tasks/schema.rs, cli/types/{plan,mod}.rs, lib.rs, migrate_support.rs, the gate_runner fixtures and goldens, glimpse/src/{config,app,runtime,transcript}.rs, glimpse/tests/cli.rs and snapshot.json, xtask/src/main.rs, xtask/src/migrate/{mod,apply,discover}.rs, .gitattributes, and the gate.md, plan-run.md, plan-store.md, plan-engine.md, plan-milestone.md and review-dispositions.md references. Not checked: macOS start-time reading (task 14 leaves that choice to the worker), and whether nextest really prints a final `FLAKY 2/2` line (taken from the note's source citation).
