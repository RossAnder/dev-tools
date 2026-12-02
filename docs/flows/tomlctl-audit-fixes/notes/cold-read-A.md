Verdict: a worker could carry out milestone A largely as written; 4 points (tasks 3, 5, 11, 14) leave a decision to the worker, no false premise was found, and 6 accept filters cannot discriminate on the present tree.

```toml sources
read_at = "c09a0935436e42e0ed84c676ba90ab4d31d8b027"
dirty = []

[[source]]
path = "tomlctl/src/plan/drift.rs"
line = 311
claim = "affected_tasks builds `files` and `uncommitted` from row entries; task 3 leaves open what these lists hold for a folder entry"

[[source]]
path = "tomlctl/src/cli/types/plan.rs"
line = 893
claim = "PlanEmitLaneCheckArgs has one run selector, the required --milestone, which also scopes the store load"

[[source]]
path = "tomlctl/src/plan/lane.rs"
line = 358
claim = "lane_check loads the store by milestone and prints run_id, store_writes and digest beside out_of_lane, other_flows and clean"

[[source]]
path = "tomlctl/src/agents/audit.rs"
line = 39
claim = "rows(dir, patterns, gates) returns {agent, command} with no report text, task or path; patterns and gates are arguments the task does not set"

[[source]]
path = "tomlctl/src/plan/schema.rs"
line = 587
claim = "ReportEntry carries kind, task, text, path and needs_person"

[[source]]
path = "tomlctl/src/tasks/add.rs"
line = 89
claim = "SPEC_FIELDS has no `ref`, so refuse_unknown refuses a spec.ref in both add and update"

[[source]]
path = "tomlctl/src/tasks/update.rs"
line = 531
claim = "keep_probes and keep_premise_probes exist where task 14 says"

[[source]]
path = "tomlctl/src/tasks/check.rs"
line = 640
claim = "overlap_pairs feeds tasks check's overlap findings; plan check reaches it through tasks::check (plan/check.rs:26), and tasks edges uses it too (tasks/edges.rs:114)"

[[source]]
path = "tomlctl/src/plan/gate_blocks.rs"
line = 281
claim = "an existing unit test name contains `piped`, which task 9's filter `pipe` matches"

[[source]]
path = "tomlctl/tests/plan_records.rs"
line = 225
claim = "existing decide_new tests match task 10's `new` filter"

[[source]]
path = "tomlctl/tests/plan_run_records.rs"
line = 537
claim = "existing `replaces` tests match task 11's `replace` filter"

[[source]]
path = "tomlctl/tests/list_grep.rs"
line = 231
claim = "an unrelated existing test name contains `echo`, so task 14's filter matches it"

[[source]]
path = "tomlctl/tests/common/mod.rs"
line = 782
claim = "tests run in process unless current_dir is set, which confirms task 18's premise"

[[source]]
path = "tomlctl/src/plan/run_gate.rs"
line = 705
claim = "whitespace_digest returns DELETED on a read error, so a directory reads as deleted, which confirms D6"

[[source]]
path = "claude/skills/tomlctl/references/plan.md"
claim = "578 lines at HEAD, under the 600 ceiling"

[[source]]
path = "claude/skills/tomlctl/SKILL.md"
line = 135
claim = "the `--omit body` example task 13 replaces"
```

## Unactionable

1. **Task 3 (match-folder-entries-in-plan-drift), Detail: "In affected[].uncommitted and files, name the dirty paths themselves, not only the entry."** "Not only" leaves the content of both lists open. They could hold the dirty paths in place of the entry, the paths plus the entry, or the entry for exact hits and the paths for folder hits. `files` also covers committed hits, and those are changed paths, not dirty ones. Today both lists hold row entries (drift.rs:311-345). Combined with "Output keys stay as they are", the worker has to choose the values on their own. The accept filter `^plan_drift::.*folder` asserts nothing about the content.

2. **Task 5 (lane-check --preflight), Detail: "--preflight (a bool on PlanEmitLaneCheckArgs, conflicting with any run selector the args carry) needs no run".** The only run selector is `--milestone`. It is required (`milestone: String`, cli/types/plan.rs:893-901), and lane_check also uses it to load the store (`load_milestone_store`, lane.rs:358). If --preflight conflicts with it, the task does not say which store scope the preflight lane is built from. If it does not conflict, nothing in the args counts as a "run selector". The task also does not settle:
   - whether `run_id`, `store_writes` and `digest`, which lane_check prints today (lane.rs:410-417), are left out;
   - whether `clean` under --preflight means `out_of_lane` is empty and nothing else;
   - how the flow-docs and `elaborating` rule applies when there is no implement window.

3. **Task 11 (plan run report --include), Detail on the audit and ignored entries.** The handover entry's text is spelled out. The audit entry's `text`, `task` and `path` are not. `agents::audit::rows` returns only `{agent, command}`, with a windowed command (audit.rs:39-71), so the worker would invent the text format. The `--ndjson` override rule matches on "same kind and text", so the orchestrator could not write an overriding row without knowing that format. The task also does not say:
   - which `patterns` and `gates` arguments to pass to `rows` (the defaults, or the milestone's gate-list commands);
   - the text format behind "quoting the rule" for ignored entries;
   - the `needs_person` value for handover and reconcile entries (ReportEntry, schema.rs:587-596).

4. **Task 14 (tasks update echo), Action: "and a spec.ref equal to the row's ref".** The Detail covers only probes. `SPEC_FIELDS` (add.rs:89-97) has no `ref`, and `refuse_unknown` (add.rs:445) is shared by add and update, so today an echoed `ref` is refused as an unknown field on both paths. The task does not say whether `tasks add` should go on refusing `spec.ref`; the constraint names only probes. Nor does it say how the parse in add.rs learns it is on the update path, or where the comparison with the row's ref happens.

## Smaller points (not counted)

- **Task 7:** the plan.md overflow fallback says to link a new reference from `claude/skills/tomlctl/SKILL.md`. That file is not among task 7's (or task 10's) files, and the constraint says "Touch no file outside this task's files". This is moot while plan.md stays at 578 lines.
- **Task 7:** giving `Graph::overlap_pairs` the folder rule also changes `tasks check` overlap findings (tasks/check.rs:640) and `tasks edges --kind overlap` (tasks/edges.rs:114) for every flow, v1 included. The task names only plan check. The milestone direction says to change nothing else a verb reports.
- **Task 8:** the Action's "route the reproduce units' edited test ... through claims::owns" does not say in which direction the dispatched entries and the row files are compared (owns or overlaps; see emit.rs:606-608). No accept check covers it.
- **Task 15:** "the usual envelope with dry_run = true" and "follows build_dry_run_plan_envelope's convention" describe two different shapes. The latter is `{ok, dry_run, would_change{...}}` (output.rs:1197). The first phrase and the unit test ("the same changed list") suggest the update envelope with a `dry_run` key added.

## False premises

None. Every premise probe holds at c09a0935: `mod lane;`, `fn names`, `files.contains(&normal_path(path))`, `fn under`, `opens_block`, `reports.push`, `pub(crate) fn rows`, `! dry_run` in update.rs, `constraints` in schedule.rs, `fn whitespace_round`, `fn ignore_rules`, `fn uncommitted_files`, `fn name_missing_part`, `cannot be supplied`, `advisory findings are triaged, not verified`, `propose_out_lands_in_the_runs_root`, `uncommitted_files` in lane.rs. These named claims also hold:
- D6's directory-as-DELETED (run_gate.rs:705);
- task 18's "review tests run in-process" (tests/common/mod.rs:704-782);
- task 7's "overlap_pairs serves plan check's unreachable-claim warning" (through tasks::check, plan/check.rs:26 and tasks/check.rs:640-652);
- task 19's FEATURES and SUBCOMMANDS in cli/types/mod.rs and `Cmd::Capabilities` as a unit variant (cmd.rs:188);
- version 0.27.0;
- plan.md at 578 lines;
- globset as a dependency.

## Check commands

I ran the worker-owned read-only checks on the present tree. Each should fail before the change, and each did, except the line-ceiling guard, which passes as a guard should:
- T1 `grep -q 'pub(crate) fn owns' tomlctl/src/plan/claims.rs`: FAIL (file absent).
- T2 `grep -q 'fn ignore_rules' .../worktree.rs && grep -q 'fn git_status' ...`: FAIL.
- T2 `! grep -q 'fn ignore_rules' tomlctl/src/plan/commit_paths.rs`: FAIL.
- T4 `grep -qi 'folder' claude/skills/tomlctl/references/plan-engine.md`: FAIL. It discriminates now, but any later mention of "folder" passes it.
- T5 `! grep -q 'uncommitted_files' tomlctl/src/plan/lane.rs`: FAIL.
- T7 and T10 `test $(wc -l < .../plan.md) -le 600`: PASS (578 lines; guard).
- T13 `! grep -q -- '--omit body' claude/skills/tomlctl/SKILL.md`: FAIL (SKILL.md:135).
- T18 `grep -q 'current_dir(&repo.root)' tomlctl/tests/review_cells.rs`: FAIL.
- T19 `grep -q '^version = "0.28.0"' tomlctl/Cargo.toml`: FAIL (0.27.0).

I did not run the cargo nextest and cargo run checks: they build the crate, and that belongs to the gate. I compared their filters with the test names that exist today. These filters already match existing tests, so they pass on the present tree with no new test written and cannot discriminate:
- T9 `(orphan|outcome_first|pipe)`: matches `a_pass_line_keeps_a_piped_command_and_a_piped_summary` (gate_blocks.rs:281).
- T10 `^plan_records::.*(new|reopen)`: matches `decide_new_*` (plan_records.rs:225, 234, 263) and `..._the_newest_version` (368).
- T11 `^plan_run_records::.*(include|replace)`: matches four existing `replaces` tests (plan_run_records.rs:537, 767, 1326, 1664).
- T12 `^tasks_read::.*(select|omit|with)`: matches 3 existing tasks_read tests.
- T13 `test(/header/)`: matches dozens of tests across output.rs, output_nesting.rs, list_limited.rs and others.
- T14 `test(/echo/)`: matches unrelated `an_invalid_grep_pattern_is_echoed_as_typed` (list_grep.rs:231), `backlog_check_grades_toml_probes_and_echoes_prose` (payload_toml.rs:290) and items.rs:3477.

The filters for T3, T4, T5, T6, T7, T8, T16 and T17 match no test name today, so they depend on new tests being named to match. Whether nextest fails a filter that matches nothing could not be checked without a build.

## Coverage

I read the worker view and the files list for tasks 1-19. I checked these files at the cited sites:
- plan/: mod.rs, drift.rs, commit_paths.rs, lane.rs, holders.rs, request.rs, emit.rs, run_gate.rs, gate_blocks.rs, run_report.rs, view.rs, schema.rs, check.rs;
- tasks/: graph.rs, check.rs, edges.rs, add.rs, update.rs, show.rs, store.rs, dispatch.rs;
- agents/audit.rs, generated.rs, output.rs;
- review/: resolve.rs, verdict.rs, schedule.rs;
- cli/types/: plan.rs, mod.rs, cmd.rs;
- tests/: review_cells.rs, common/mod.rs, and the test names in the integration files the tasks name;
- references: plan.md, plan-run.md, plan-engine.md, SKILL.md, and the line counts of the other references;
- tomlctl/Cargo.toml.

I did not check anything that needs a build: compile, clippy, nextest, `cargo run --help`, or the dispatch-tests gate.
