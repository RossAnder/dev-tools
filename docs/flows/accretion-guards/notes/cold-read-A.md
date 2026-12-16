Verdict: milestone A can mostly be carried out as written. Three points would stop a worker or force a guess (tasks 6, 4 and 7), there is one minor false premise (task 5), and two worker grep checks have a half that cannot discriminate.

```toml sources
read_at = "76465e0182cb1294b5fc4b540be6ea4a6997d39a"
dirty = []

[[source]]
path = "tomlctl/src/review/cells/mod.rs"
line = 437
claim = "pick_lenses takes catalogue, run, signals, scope and forced, with no store path or flow"

[[source]]
path = "tomlctl/src/review/cells/mod.rs"
line = 370
claim = "coverage_accounting(root, store, run_id) has no store path to tell whether the run is flow-bound"

[[source]]
path = "tomlctl/src/review/store.rs"
line = 98
claim = "Run carries no flow or store-path field"

[[source]]
path = "tomlctl/src/review/add.rs"
line = 432
claim = "store_slug derives the flow from a Target's path, which only the callers hold"

[[source]]
path = "tomlctl/src/review/cells/propose.rs"
line = 381
claim = "pick_lenses caller outside task 6's files"

[[source]]
path = "tomlctl/src/review/cells/append.rs"
line = 237
claim = "coverage_accounting caller outside task 6's files"

[[source]]
path = "tomlctl/src/review/runs.rs"
line = 972
claim = "coverage_accounting caller (run finish) outside task 6's files"

[[source]]
path = "tomlctl/src/review/digest.rs"
line = 108
claim = "coverage_accounting caller outside task 6's files"

[[source]]
path = "tomlctl/src/review/reconcile.rs"
line = 101
claim = "reconcile() runs once on a trial copy and again inside store::mutate, and the second report is the one printed"

[[source]]
path = "tomlctl/src/review/reconcile.rs"
line = 187
claim = "the point a finding is set Resolved is inside the pure reconcile() function"

[[source]]
path = "tomlctl/src/review/bounds.rs"
line = 277
claim = "order_on_one_line refuses stamps on two ancestry lines, and compute errs when the oldest stamp has no parent"

[[source]]
path = "tomlctl/src/review/query.rs"
line = 445
claim = "the finder projection branch where flow_base would be added, and its context-free base/head"

[[source]]
path = "tomlctl/src/plan/check/git_index.rs"
line = 76
claim = "the plan/spec-git-index warning is built in check/git_index.rs, not check.rs"

[[source]]
path = "tomlctl/src/plan/check.rs"
line = 230
claim = "the unapproved-plan test is plan.approvals.is_empty() in run, and spec_findings/row_spec_findings take no plan"

[[source]]
path = "claude/skills/tomlctl/references/plan-engine.md"
line = 194
claim = "'conflicts' already appears in the reference, so task 9's doc grep passes on the present tree"

[[source]]
path = "tomlctl/tests/capabilities.rs"
line = 1678
claim = "'owners' already appears in a comment, so half of task 2's capability grep passes on the present tree"

[[source]]
path = "claude/skills/review-method/SKILL.md"
line = 58
claim = "fix_files has a row in both the defect table (58) and the cleanup table (78)"

[[source]]
path = "tomlctl/src/generated.rs"
line = 158
claim = "the input matcher is an inline GlobSet plus the private folder_holds, which task 1 must expose"

[[source]]
path = "tomlctl/src/store_guard.rs"
line = 137
claim = "inputs.toml registration site; the six sites D5 names match rg over tomlctl/src"
```

## Unactionable

1. **Task 6, the worker cannot tell a run is flow-bound inside its own files.** The detail says "A run is flow-bound when its store lies under .claude/flows/<slug>/ and that directory holds plan.toml. In pick_lenses, a lens whose flow_at …". `pick_lenses` (tomlctl/src/review/cells/mod.rs:437) is given only `catalogue, run, signals, scope, forced`. `coverage_accounting` (mod.rs:370) is given `root, store, run_id`. `Run` (store.rs:98) carries no flow or store path, and `Store` holds no path either. The only way to get a store's slug is `store_slug(&Target)` (add.rs:432), and only the callers hold a `Target`. Those callers are propose.rs:381, append.rs:237, runs.rs:972 (finish) and digest.rs:108, and none of them is in task 6's files. Its accept needs finish to refuse a missing cell, which goes through runs.rs:972. With "Touch no file outside this task's files", the worker would have to guess at another source for the flow, or stop with a scope request. What is missing: either those four caller files in `files`, or a stated way to work out flow-boundness from what `pick_lenses` and `coverage_accounting` already receive.

2. **Task 4, where the owner append runs is left open, and the obvious reading gets it wrong.** The detail says "at the point a finding is set resolved … call concern_owners::append" and "Report each append under a new owners key … action being added or replaced". That point is inside `reconcile()` (reconcile.rs:187). `run` calls that function twice: once on a trial copy, then again inside `store::mutate` (reconcile.rs:101-104), and it prints the second report. An append made at that point writes `.claude/owners.toml` during the trial and again while the review store's lock is held. The second pass would also report a freshly added entry as `replaced`. The spec does not say whether the append belongs after `store::mutate`, collected from the resolved list, or somewhere else. A deep worker may spot this, but the text as written points them into it.

3. **Task 7, what happens when flow_base cannot be computed is unspecified.** The detail defines flow_base as "the first parent of the oldest commit any row of the flow's task store is stamped with" and says "Compute it in bounds.rs beside the existing flow bounds and reuse what that code already reads". That code refuses with an error when stamps lie on two ancestry lines (`order_on_one_line`, bounds.rs:277), when the oldest stamp has no parent, and when a stamp does not resolve. The spec covers "no stamped commit" (no key) and leaves these cases open. Should the finder projection, which every finder dispatch reads, fail, or just leave flow_base out? The worker has to choose.

Minor, not counted: task 4 says to add "the field's row to the finding table of the review-method skill". `fix_files` has a row in both the defect table (SKILL.md:58) and the cleanup table (SKILL.md:78), and the field shares fix_files's kinds, so the likely reading is both tables. The accept grep passes on either.

## False premises

1. **Task 5 precedent:** "the plan/spec-git-index warning in tomlctl/src/plan/check.rs". The warning is built in `tomlctl/src/plan/check/git_index.rs:76`. check.rs only names it in its module doc (check.rs:11). This costs little: a grep finds it.

A related trap that is not a false premise: task 5's "the plan carries no approval yet (the test file_chain_findings already makes)" means the condition `plan.approvals.is_empty()` at check.rs:230. `file_chain_findings` is a function, not a test. The named precedent `row_spec_findings` (check.rs:778), and its caller `spec_findings` (check.rs:705), receive no plan, so the worker has to thread the approval state through or add a separate pass. That can be done within the task's files.

## Premises (all run, read-only)

All 15 base premises hold at 76465e01: FLOW_DATA_FILES `[&str; 3]`; generated `load`/`touched`; `Inputs`/`Cmd::Inputs`; the Generators bullets line; `field(Finding, "fix_files"`; `FindingStatus::Resolved`; `fn row_spec_findings`; APPLY_WHEN_KEYS of four; `pick_lenses(&catalogue, run, &signals, &scope, &[])`; `row.insert("base".into(), json!(run.base))`; `PerKloc(i64)`; `const DETECT_KEYS`; `"files": task.files`; `fn owns_folded`. The after:1 and after:2 premises fail now, as they should. D5's six inputs.toml registration sites match `rg inputs.toml tomlctl/src` (layout.rs:49, store_guard.rs:137, flow/tracking.rs:45, plan/claims.rs:16/124, plan/holders.rs:80, review/bounds.rs:386). Every file a task edits exists, and every new file is absent.

## Check commands

Worker grep checks, run against the present tree. Each should fail until its task lands:
- T1 `grep -q 'owners.toml' …layout.rs && … store_guard.rs && … tracking.rs && … holders.rs`: fails now. Discriminates.
- T2 `grep -q '"owners"' tomlctl/src/cli/types/mod.rs && grep -q 'owners' tomlctl/tests/capabilities.rs`: fails now, but only because of the mod.rs half. **The capabilities.rs half already passes** (capabilities.rs:1678, the comment "Accept-check owners"), so on its own it proves nothing.
- T2 `test -f …/references/owners.md && grep -q 'references/owners.md' …/SKILL.md`: fails now. Discriminates.
- T4 ``grep -q '^| `owner` |' claude/skills/review-method/SKILL.md``: fails now. Discriminates.
- T5 `grep -q 'plan/spec-no-precedent' …/plan.md`: fails now. Discriminates.
- T6 `grep -q 'flow_at' claude/skills/review-lenses/SKILL.md`: fails now. Discriminates.
- T7 `grep -q 'flow_base' …/review-runs.md`: fails now. Discriminates.
- T8 `grep -q 'test_lines' claude/skills/review-lenses/SKILL.md`: fails now. Discriminates.
- T9 `grep -q 'conflicts' claude/skills/tomlctl/references/plan-engine.md`: **passes now** (plan-engine.md:194, "conflicts with `--base`"). It cannot discriminate. A pattern such as `` `conflicts` `` or `tasks[].conflicts` would.
- T10 the loop over the six names in mod.rs: fails now. Discriminates.

Gate-run nextest filters were not run, because they write the build and belong to the gate. A name search shows no existing test function matches `concern_owners`, `owner_lines`, `reconcile_appends_owner`, `spec_no_precedent`, `flow_at`, `flow_base`, `test_lines` or `launch_conflicts`. The only hit is the helper `seed_flow_at` (backlog_write.rs:954), which is not a test. So each filter selects only the new tests, and as long as nextest fails a filter that matches nothing, each fails until its tests exist. `test(/^owners::/)` matches no current module.

## Coverage

Read the worker view and the files list of tasks 1–10, and the code behind every premise and named site: generated.rs, store_guard.rs, layout.rs, flow/tracking.rs, plan/claims.rs, plan/holders.rs, review/bounds.rs, inputs.rs (write path), plan/view.rs generator_lines, review/fields.rs, review/reconcile.rs, plan/check.rs, review/cells/mod.rs, review/query.rs, review/survey.rs, plan/emit.rs, plan/commit_paths.rs, cli/types/{mod,cmd,inputs}.rs, tests/capabilities.rs, the review-method finding tables and vocabulary.toml. Every task cites `design/direction.md#milestone-a`, which resolves under docs/flows/accretion-guards/design/. Not checked: the cargo builds and tests (gate-only), and whether the dispatch-test subset accepts the new reference text.
