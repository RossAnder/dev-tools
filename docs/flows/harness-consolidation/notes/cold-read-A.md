Verdict: a worker could carry out milestone A mostly as written; 4 unactionable points (tasks 2, 7, 10, 13) and 1 false premise (task 10) would stop or mislead it.

```toml sources
read_at = "86f3e39f52ed4e788c854f094a322032594d8ce6"
dirty = []

[[source]]
path = "tomlctl/src/items.rs"
line = 1380
claim = "the ndjson parsers task 2 never assigns to items/ndjson.rs; the kept apply path calls ledger dedup_id helpers (:358, :568, :1050)"

[[source]]
path = "docs/ideas/consolidation/survey-3-tomlctl.md"
line = 176
claim = "the survey row task 2 cites lists array_append as staying, where task 2 puts it in ledger.rs"

[[source]]
path = "tomlctl/src/backlog/reconcile.rs"
line = 189
claim = "survey, promoted_claims and classify are private and survey can write the flow store through adopt_links"

[[source]]
path = "tomlctl/src/flow/resolve.rs"
line = 319
claim = "step 4 falls through to step 5 on a missing context, it does not try the next registry entry"

[[source]]
path = "tomlctl/tests/flow_resolve.rs"
line = 318
claim = "the cited tests pin exclusion of complete flows in scope-glob (:318) and branch-match (:597), not registry behaviour"

[[source]]
path = "tomlctl/src/flow/init.rs"
line = 486
claim = "the dry-run envelope reports execution_record_bootstrap, which task 13 does not address"

[[source]]
path = "tomlctl/src/flow/tracking.rs"
line = 38
claim = "PATTERNS is a const &[&str] of composed literals that cannot be built from consts in a const context"

[[source]]
path = "tomlctl/src/plan/emit.rs"
line = 556
claim = "FLOW_REVIEW_SUFFIX and SCOPE_REVIEW_PREFIX are composed consts used in strip_suffix and in inline format args"

[[source]]
path = "tomlctl/src/cli/dispatch/tests/skills.rs"
line = 1357
claim = "invokes_skill and its helpers sit before the carrier test and their own test runs to the end of the file at :1920"
```

## Unactionable

1. **Task 2, Files: `tomlctl/src/items/ndjson.rs` (new).** The Action and Detail split items.rs into
   "kept" (mod.rs) and "ledger" (ledger.rs), but never say what goes into ndjson.rs. A worker has to
   guess. The likely reading is `parse_ndjson*`, `numbered_lines`, `NDJSON_*` and `row_*`
   (items.rs:1380-1570), but the plan does not settle it. The partition also leaves many items
   unlisted, so the worker would have to place them alone: `items_add_many`,
   `compute_apply_mutation_minting` (which calls `next_id_number`, ledger-classed, at :1868),
   `compute_remove_mutation_recorded`, `find_dedupe_match`, `Item`/`DispositionError`. The kept apply
   path also calls the ledger dedup_id helpers (`apply_dedup_id_on_add`/`_on_update` at :358, :568
   and :1050). So the Outcome claim, "a file that a later milestone deletes whole", does not hold for
   any split the worker can make without changing behaviour, and the worker gets no guidance on which
   way to resolve those edges.
   Side note: the Detail puts `array_append` and `compute_array_append_mutation` on the ledger side,
   but survey-3 row 176, which the Detail cites as the partition, lists `array_append` as staying.
   It is a live generic verb (`doc array-append`, cli/dispatch/doc.rs:15, :289). The accept check
   pins the task's version, so the worker can follow the task, but the two sources disagree.

2. **Task 7, Detail "backlog, the promoted backlog rows that still claim the flow after reconciling,
   as backlog reconcile --flow classifies them", with the Constraints "Read the review store and
   backlog through their existing modules; write only context.toml and the registry" and "Touch no
   file outside this task's files".** The classification is private in backlog/reconcile.rs:
   `survey` (:189), `promoted_claims` (:221) and `classify` (:356) are plain `fn`. The `Bucket` enum
   (:30) is not exported either. Also, "after reconciling" goes through `survey(…, adopt, …)`, which
   with adopt set writes the flow stores (`adopt_links`). reconcile.rs is not in the task's files.
   The worker has to choose between editing a file outside its set, re-implementing the
   classification in close.rs (not "through their existing modules"), or dropping the adopt step.
   The plan settles none of these. Task 9's backlog-warning case depends on the choice.

3. **Task 10, Action "pass over a complete flow, warning and falling through as for a missing
   context", with Detail "add a case: a complete flow newest in the registry is skipped and the
   in-progress one resolves".** On a missing context, falling through at step 4 goes on to step 5,
   branch-match (resolve.rs:319-341). It does not try the next registry entry, so with no `--branch`
   the in-progress flow would not resolve. To satisfy the new case, the complete entries have to be
   filtered out before `best_binding_match`/`pick_active_latest` score them, which contradicts
   "falling through as for a missing context". The worker has to decide which mechanism to use and
   what `source` (active-latest or branch-match) the new test should expect.

4. **Task 13, Action "Remove the execution-record bootstrap from init_flow … and update the tests
   that expect it in the created list".** The task does not say what to do with the dry-run
   envelope's `would_change.execution_record_bootstrap` (init.rs:486), which tests/flow_init.rs also
   reads. If kept, it reports `true` for a file init no longer creates. It also does not say whether
   the seeded context.toml still writes `[artifacts].execution_record` (flow_doctor.rs:57 seeds it,
   and doctor.rs:577 checks it). The worker has to decide whether to drop the field, keep it, or
   force it false.

Softer points, not counted:
- Tasks 4 and 5 say to build `FLOW_REVIEW_SUFFIX`/`SCOPE_REVIEW_PREFIX` (emit.rs:556-557, used in
  `strip_suffix` and in inline `{NAME}` format args) and the `PATTERNS` const array
  (tracking.rs:38-49) "from crate::layout". Stable Rust cannot concatenate `&str` consts in a const
  context, and the crate has no const_format. The worker has to change these to runtime values
  (format!/LazyLock), and nothing names a preferred form. Any form that preserves the values meets
  the constraints, so this is a choice a worker can make.
- Task 1 is titled "blocks, contracts and carriers modules" and the Detail gives the contract tests'
  range, but Files has no contracts.rs and the Action says skills.rs keeps the rest. Read together,
  these settle it: the contract tests stay in skills.rs. The carrier range "about :1509-1800" leaves
  out `invokes_skill` and its helpers (:1357-1507) and the test `invokes_skill_requires_an_invocation_phrase`
  (:1761-1920). The carrier test calls `invokes_skill` (:1721), so moving it "verbatim" without them
  would need a visibility change in skills.rs. The worker should move them together.
- Task 11 adds the registry to `exempt_stores`, which plan/lane.rs:556 also reads, so the registry
  also becomes lane-exempt. That is probably intended, but the task does not say so.

## False premises

1. **Task 10, Detail "Update the tests that pin today's behaviour (flow_resolve.rs around :318 and
   :597)".** tests/flow_resolve.rs:318 `scope_glob_excludes_complete_status_flows` and :597
   `branch_match_picks_in_progress_flow_excluding_complete` pin that complete flows are *excluded*
   in the scope-glob and branch-match steps. That already agrees with the new behaviour, and it is in
   steps this task does not change. No test in the file pins the registry steps (3 and 4) returning
   a complete flow: `complete` appears only at :15, :138, :315-323 and :594-603. The cited tests do
   not need changing, so a worker looking for what to "update" finds nothing.

## Check commands (read-only ones, run on the present tree at 86f3e39f)

Every forward grep check fails on the present tree, so each one tells the before state from the after:
- t1 `grep -q 'fn carrier_invokes_required_skills' …/tests/carriers.rs`: exit 2, no such file. The
  blocks.rs check also exits 2. Premise (both tests in skills.rs): exit 0, holds.
- t2 `test -f tomlctl/src/items/ledger.rs && test ! -e tomlctl/src/items.rs && …`: exit 1.
- t3 `grep -q 'REVIEW_STORE_FILE' tomlctl/src/layout.rs && …`: exit 2, no layout.rs.
- t4 four `grep -q 'layout::'` on plan/{store,lane,emit,claims}.rs: exit 1.
- t5 `grep -q 'layout::'` on store_guard.rs, review/stats.rs, flow/tracking.rs: exit 1.
- t6 `grep -q 'layout::'` on review/fields.rs, review/catalogue.rs, agents/correlate.rs: exit 1.
- t7 `test -f tomlctl/src/plan/close.rs && grep -q 'mod close' …`: exit 1. Premise
  `grep -q 'pub(crate) fn deregister' tomlctl/src/flow/init.rs`: exit 0, holds (init.rs:353).
- t8 `grep -q '"plan_close"' …/cli/types/mod.rs && …`: exit 1.
- t11 `grep -q 'active-flow.toml' tomlctl/src/plan/claims.rs`: exit 1.
- t12 `! grep -q 'status == "review"' tomlctl/src/backlog/target.rs`: exit 1 (target.rs:40 holds it).
- t14 `! grep -q 'execution-record-exists' tomlctl/src/flow/doctor.rs`: exit 1.

Not run, because they build (gate-run): the cargo test/nextest checks of tasks 1, 2, 6, 8, 9, 10, 11,
13 and 14. Their filters name modules that exist or that the tasks create: `mod flow_resolve`,
`mod plan_approve` in tests/it.rs, tests/plan_commit_paths.rs, tests/flow_doctor.rs,
tests/flow_init.rs and tests/plan_open.rs all exist.

Premises confirmed against code: review/store.rs STORE_FILE/SCOPE_DIR/RUNS_DIR (:53-59);
plan/store.rs REVIEW_STORE_FILE (:33); plan/lane.rs REVIEW_STORE (:44); emit.rs REVIEW_RUNS_DIR,
FLOW_REVIEW_SUFFIX, SCOPE_REVIEW_PREFIX (:554-557); claims.rs FlowPaths literal (:124);
store_guard.rs (:145, :165); review/stats.rs walk (:274, :280); tracking.rs RUNS_DIR (:32);
fields.rs COMMANDS (:343); catalogue.rs default_builtin_root (:2260); correlate.rs ledger regex
(:264-268); approve.rs activate sets `updated` (:582-597); tasks::milestones::schedule is pub(crate)
(milestones.rs:114); FEATURES (cli/types/mod.rs:40) and the README feature block (:334);
Target::is_closed (target.rs:39-40) and its tests (:308, triage.rs:1444); glimpse/src/flows.rs:214
and :234 seed `review` but only test parsing; init_flow bootstrap (init.rs:568); doctor
execution-record checks (doctor.rs:360-403). The output_options leaf gate
(tests/output_options.rs:2811) that task 7's new verb would trip is covered by task 8 in the same
milestone. Every task cites `design/direction.md#milestone-a`, and task 3 also cites `#overarching`.

Coverage: tasks 1-14, each read through its worker view and its files list. I read the files those
tasks name, plus the precedents and callers needed to check premises (items.rs, skills.rs,
resolve.rs, reconcile.rs, init.rs, doctor.rs, claims.rs, emit.rs, tracking.rs, survey-3 row 176). I
did not read the notes the tasks cite (notes/hot-files.md, notes/flow-closer.md), because reads must
stay cold. Their line claims were checked against the code instead. I could not check the build-time
accept checks; they are left to the gate.
