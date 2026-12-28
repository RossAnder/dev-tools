Verdict: yes, 27 duplicates; five already behave differently, led by the lookup of a finding, cell or run by id (tomlctl/src/review/cover.rs:218) and the paths a cleanup's fix edits (tomlctl/src/review/select.rs:180)

```toml sources
read_at = "1abdb14d04d9dc7f246386a2ac399207f58a175b"
dirty = ["tomlctl/src/convert.rs", "tomlctl/src/flow/tracking.rs", "tomlctl/src/gate/base.rs", "tomlctl/src/io.rs", "tomlctl/src/layout.rs", "tomlctl/src/plan/task_check.rs", "tomlctl/src/repo_files.rs", "tomlctl/src/review/add.rs", "tomlctl/src/review/apply.rs", "tomlctl/src/review/bounds.rs", "tomlctl/src/review/catalogue.rs", "tomlctl/src/review/cells/append.rs", "tomlctl/src/review/cells/mod.rs", "tomlctl/src/review/cells/propose.rs", "tomlctl/src/review/cover.rs", "tomlctl/src/review/digest.rs", "tomlctl/src/review/escalation.rs", "tomlctl/src/review/fields.rs", "tomlctl/src/review/query.rs", "tomlctl/src/review/reconcile.rs", "tomlctl/src/review/reproduce.rs", "tomlctl/src/review/resolve.rs", "tomlctl/src/review/runs.rs", "tomlctl/src/review/schedule.rs", "tomlctl/src/review/settle.rs", "tomlctl/src/review/stats.rs", "tomlctl/src/review/store.rs", "tomlctl/src/review/survey.rs", "tomlctl/src/review/target.rs", "tomlctl/src/review/triage.rs", "tomlctl/src/review/verdict.rs", "tomlctl/src/tasks/graph.rs", "tomlctl/src/time.rs"]

[[source]]
path = "tomlctl/src/review/store.rs"
line = 1507
claim = "find_run is the one shared lookup, and it answers not_found; findings and cells have none"

[[source]]
path = "tomlctl/src/review/cover.rs"
line = 218
claim = "an unknown cell is a validation error; lines 142-148 spell the flow's record files"

[[source]]
path = "tomlctl/src/review/anchor.rs"
line = 63
claim = "an unknown finding is a not_found error"

[[source]]
path = "tomlctl/src/review/settle.rs"
line = 305
claim = "an unknown finding is a validation error; line 398 reads proposal_at"

[[source]]
path = "tomlctl/src/review/select.rs"
line = 180
claim = "the test-removal check reads edited_paths and leaves out fix_files"

[[source]]
path = "tomlctl/src/review/fields.rs"
line = 1458
claim = "routing reads edited_paths and fix_files; also the outcome words, the concern cap and the old-text sentence"

[[source]]
path = "tomlctl/src/review/schedule.rs"
line = 562
claim = "edited() joins edited_paths and fix_files; also live_task and reaches"

[[source]]
path = "tomlctl/src/review/stats.rs"
line = 669
claim = "the per-lens table leaves out probes only; also cluster_root, Axis, sorted_entries and ceiling_overrides"

[[source]]
path = "tomlctl/src/review/catalogue.rs"
line = 1283
claim = "is_lens_concern leaves out probes and checks; also the concern cap, the +id/-id reader and the project layer path"

[[source]]
path = "tomlctl/src/review/reconcile.rs"
line = 91
claim = "a missing task store is a validation error; also the finding-link tests"

[[source]]
path = "tomlctl/src/review/reproduce.rs"
line = 381
claim = "a missing task store is a not_found error; also the id list and the finding-link test"

[[source]]
path = "tomlctl/src/review/bounds.rs"
line = 56
claim = "a missing task store is a validation error; also a NUL-separated path list"

[[source]]
path = "tomlctl/src/review/digest.rs"
line = 256
claim = "proposal_at is printed whatever text it holds; also report_rows and the ceiling overrides"

[[source]]
path = "tomlctl/src/review/cells/mod.rs"
line = 58
claim = "per_cell_max, PathSet, list_tracked, clean_path and flow_bound"

[[source]]
path = "tomlctl/src/review/cells/propose.rs"
line = 219
claim = "task_store_path, load_tasks, single_kind_scope, parse_lens_edits and CF_CONCERN"

[[source]]
path = "tomlctl/src/review/cells/append.rs"
line = 301
claim = "newest_wave, and the correctness literal at line 24"

[[source]]
path = "tomlctl/src/review/cells/slicing.rs"
line = 168
claim = "which file kinds a lens reads"

[[source]]
path = "tomlctl/src/review/query.rs"
line = 472
claim = "Within, the --in matcher; also the flow test, the excerpt read and the lookups of review show"

[[source]]
path = "tomlctl/src/review/runs.rs"
line = 415
claim = "plan_flow_slug; also the line count, the two time formats and the lens layer path"

[[source]]
path = "tomlctl/src/review/survey.rs"
line = 563
claim = "list_tracked and line_count"

[[source]]
path = "tomlctl/src/review/add.rs"
line = 433
claim = "store_slug, flow_plan, flow_slug, read_normalised and finish_row"

[[source]]
path = "tomlctl/src/review/triage.rs"
line = 1203
claim = "finish_row; also distinct_ids, the picks test, the tier stamp and the four flag lists"

[[source]]
path = "tomlctl/src/review/resolve.rs"
line = 519
claim = "stamp_tier, and the Outcome words at line 104"

[[source]]
path = "tomlctl/src/review/verdict.rs"
line = 433
claim = "the tier stamp, and prose read by hand at lines 197 and 207"

[[source]]
path = "tomlctl/src/review/escalation.rs"
line = 409
claim = "open_escalation's own cell lookup, a validation error"

[[source]]
path = "tomlctl/src/review/facade.rs"
line = 29
claim = "a finding lookup answering not_found"

[[source]]
path = "tomlctl/src/review/apply.rs"
line = 188
claim = "finding ids trimmed and freed of repeats by hand"

[[source]]
path = "tomlctl/src/review/schema_out.rs"
line = 306
claim = "sealed_statuses, and the old-text sentence at line 152"

[[source]]
path = "tomlctl/src/review/target.rs"
line = 25
claim = "RecordTarget::file names the flow's record files"

[[source]]
path = "tomlctl/src/union_find.rs"
line = 5
claim = "the shared union-find"

[[source]]
path = "tomlctl/src/time.rs"
line = 74
claim = "now_toml_datetime, the clock to whole seconds; as_date and instant are beside it"

[[source]]
path = "tomlctl/src/io.rs"
line = 460
claim = "read_prose; read_dir_sorted is at line 1989"

[[source]]
path = "tomlctl/src/layout.rs"
line = 37
claim = "LENS_SKILL_DIR"

[[source]]
path = "tomlctl/src/convert.rs"
line = 43
claim = "distinct"

[[source]]
path = "tomlctl/src/tasks/graph.rs"
line = 265
claim = "closure_up, the typed task graph's own walk"

[[source]]
path = "tomlctl/src/gate/base.rs"
line = 396
claim = "nul_split, private to the gate"

[[source]]
path = "tomlctl/src/repo_files.rs"
line = 77
claim = "another reader of a NUL-separated path list"

[[source]]
path = "tomlctl/src/flow/tracking.rs"
line = 377
claim = "another reader of a NUL-separated path list"

[[source]]
path = "tomlctl/src/plan/task_check.rs"
line = 793
claim = "another reader of a NUL-separated path list"
```

```toml duplicates
[[duplicate]]
what = "looking up a finding, cell or run by id and refusing an unknown one: the same mistake is validation from some verbs and not_found from others"
copies = ["tomlctl/src/review/store.rs:1507", "tomlctl/src/review/add.rs:245", "tomlctl/src/review/cover.rs:218", "tomlctl/src/review/escalation.rs:409", "tomlctl/src/review/settle.rs:305", "tomlctl/src/review/anchor.rs:63", "tomlctl/src/review/reproduce.rs:342", "tomlctl/src/review/facade.rs:29", "tomlctl/src/review/query.rs:271", "tomlctl/src/review/select.rs:169", "tomlctl/src/review/triage.rs:1006"]
home = "tomlctl/src/review/store.rs"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "the paths a cleanup's fix edits: routing and scheduling count fix_files, the hold on test removals does not, and the ordering of prose fixes works out the edit target again"
copies = ["tomlctl/src/review/fields.rs:1458", "tomlctl/src/review/schedule.rs:562", "tomlctl/src/review/schedule.rs:739", "tomlctl/src/review/select.rs:180"]
home = "tomlctl/src/review/store.rs"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "whether a cell's concern is a lens, a probe or a check: review stats leaves out probes only, so a check gets a row in the per-lens table"
copies = ["tomlctl/src/review/catalogue.rs:1283", "tomlctl/src/review/stats.rs:109", "tomlctl/src/review/stats.rs:669", "tomlctl/src/review/stats.rs:678", "tomlctl/src/review/stats.rs:719", "tomlctl/src/review/fields.rs:1013"]
home = "tomlctl/src/review/catalogue.rs"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "opening the task store of a named flow and refusing a flow that has none: validation from two verbs, not_found from the third"
copies = ["tomlctl/src/review/bounds.rs:55", "tomlctl/src/review/reconcile.rs:90", "tomlctl/src/review/reproduce.rs:380"]
home = "tomlctl/src/tasks/store.rs"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "which stored forms of proposal_at can be read: the digest prints any text, settle counts one that does not parse as missing"
copies = ["tomlctl/src/review/digest.rs:256", "tomlctl/src/review/settle.rs:398"]
home = "tomlctl/src/review/settle.rs"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "how many concerns a cell may hold, by depth for lenses and three for checks"
copies = ["tomlctl/src/review/cells/mod.rs:58", "tomlctl/src/review/catalogue.rs:895", "tomlctl/src/review/catalogue.rs:868", "tomlctl/src/review/cells/propose.rs:444", "tomlctl/src/review/cells/propose.rs:775", "tomlctl/src/review/cells/propose.rs:813", "tomlctl/src/review/fields.rs:588"]
home = "tomlctl/src/review/catalogue.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "the bookkeeping fields a minted finding row carries: run, cell, seen_in, family, anchor, related, status, first_seen"
copies = ["tomlctl/src/review/add.rs:718", "tomlctl/src/review/triage.rs:1203"]
home = "tomlctl/src/review/add.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "stamping a finding's tier from its own verdicts as it opens"
copies = ["tomlctl/src/review/resolve.rs:519", "tomlctl/src/review/verdict.rs:433", "tomlctl/src/review/triage.rs:791"]
home = "tomlctl/src/review/tier.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "whether a review store belongs to a flow that holds a plan.toml"
copies = ["tomlctl/src/review/cells/mod.rs:421", "tomlctl/src/review/add.rs:450", "tomlctl/src/review/query.rs:456", "tomlctl/src/review/runs.rs:415"]
home = "tomlctl/src/review/store.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "finding, reading and walking a flow's task rows: the proposal parses tasks.toml by hand and walks needs itself, beside the typed store and its graph"
copies = ["tomlctl/src/review/cells/propose.rs:219", "tomlctl/src/review/cells/propose.rs:225", "tomlctl/src/review/cells/propose.rs:261", "tomlctl/src/review/schedule.rs:789", "tomlctl/src/review/add.rs:433", "tomlctl/src/tasks/graph.rs:265"]
home = "tomlctl/src/tasks/graph.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "matching a path against slice entries, a glob that stops at a slash or anything under a plain path"
copies = ["tomlctl/src/review/cells/mod.rs:107", "tomlctl/src/review/query.rs:472"]
home = "tomlctl/src/review/cells/mod.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "which file kinds a judgement lens reads: its kinds, or code when it names none"
copies = ["tomlctl/src/review/cells/slicing.rs:168", "tomlctl/src/review/cells/propose.rs:93"]
home = "tomlctl/src/review/cells/slicing.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "whether a finding_links entry ties a finding of this review store to a task"
copies = ["tomlctl/src/review/reconcile.rs:239", "tomlctl/src/review/reconcile.rs:263", "tomlctl/src/review/reconcile.rs:286", "tomlctl/src/review/schedule.rs:1322", "tomlctl/src/review/reproduce.rs:374"]
home = "tomlctl/src/tasks/schema.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "which runs a finding belongs to: its own, or one in its seen_in"
copies = ["tomlctl/src/review/triage.rs:523", "tomlctl/src/review/digest.rs:504"]
home = "tomlctl/src/review/store.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "listing the tracked files with the same git call, and splitting git's NUL-separated paths into a list"
copies = ["tomlctl/src/review/survey.rs:563", "tomlctl/src/review/cells/mod.rs:89", "tomlctl/src/review/bounds.rs:269", "tomlctl/src/review/runs.rs:572", "tomlctl/src/review/runs.rs:611", "tomlctl/src/gate/base.rs:396", "tomlctl/src/repo_files.rs:77", "tomlctl/src/flow/tracking.rs:377", "tomlctl/src/plan/task_check.rs:793"]
home = "tomlctl/src/git_stdin.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "reading a list of finding ids as given: trimmed, blanks and repeats dropped, an empty list refused"
copies = ["tomlctl/src/review/triage.rs:472", "tomlctl/src/review/apply.rs:188", "tomlctl/src/review/reproduce.rs:312", "tomlctl/src/review/select.rs:73"]
home = "tomlctl/src/review/mod.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "counting a file's lines, an unterminated last line included"
copies = ["tomlctl/src/review/survey.rs:636", "tomlctl/src/review/runs.rs:618"]
home = "tomlctl/src/review/survey.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "reading a +id or -id edit into its sign and id, with the same refusal"
copies = ["tomlctl/src/review/catalogue.rs:1006", "tomlctl/src/review/catalogue.rs:990", "tomlctl/src/review/catalogue.rs:1227", "tomlctl/src/review/cells/propose.rs:306"]
home = "tomlctl/src/review/catalogue.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "the files and folders the review names by hand: the project lens folder, and a flow's tasks.toml and plan.toml"
copies = ["tomlctl/src/review/runs.rs:556", "tomlctl/src/review/catalogue.rs:2150", "tomlctl/src/review/cover.rs:142", "tomlctl/src/review/target.rs:25"]
home = "tomlctl/src/layout.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "reading a run's ceiling_overrides entries"
copies = ["tomlctl/src/review/digest.rs:939", "tomlctl/src/review/stats.rs:778"]
home = "tomlctl/src/review/store.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "a list of words beside the enum that already holds them: finding outcomes, stats axes, sealed cell statuses"
copies = ["tomlctl/src/review/fields.rs:238", "tomlctl/src/review/resolve.rs:80", "tomlctl/src/review/stats.rs:121", "tomlctl/src/review/stats.rs:124", "tomlctl/src/review/cover.rs:68", "tomlctl/src/review/schema_out.rs:306"]
home = "tomlctl/src/review/fields.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "the lens a context-free cell stands in for, named by a constant and again by its text"
copies = ["tomlctl/src/review/cells/propose.rs:40", "tomlctl/src/review/cells/append.rs:24"]
home = "tomlctl/src/review/cells/propose.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "the sentence that says when old is required, in the refusal and in the schema"
copies = ["tomlctl/src/review/fields.rs:997", "tomlctl/src/review/schema_out.rs:152"]
home = "tomlctl/src/review/fields.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "the review triage mode flags, listed four times over"
copies = ["tomlctl/src/review/triage.rs:100", "tomlctl/src/review/triage.rs:116", "tomlctl/src/review/triage.rs:134", "tomlctl/src/review/triage.rs:150"]
home = "tomlctl/src/review/triage.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "union-find, beside the shared module"
copies = ["tomlctl/src/review/stats.rs:1203", "tomlctl/src/review/stats.rs:1244", "tomlctl/src/union_find.rs:5"]
home = "tomlctl/src/union_find.rs"
class = "passed-over"
shipped = true
older = true

[[duplicate]]
what = "reading a prose flag or its file twin, CRLF read as LF and trimmed, beside io::read_prose"
copies = ["tomlctl/src/review/verdict.rs:197", "tomlctl/src/review/verdict.rs:207", "tomlctl/src/io.rs:460"]
home = "tomlctl/src/io.rs"
class = "passed-over"
shipped = true
older = true

[[duplicate]]
what = "five small helpers written out where one exists: the clock as text, a sorted folder listing, a run's highest wave, a repository file read with LF endings, a path without its ./ and closing slash"
copies = ["tomlctl/src/review/runs.rs:304", "tomlctl/src/review/runs.rs:911", "tomlctl/src/time.rs:74", "tomlctl/src/review/stats.rs:273", "tomlctl/src/io.rs:1989", "tomlctl/src/review/cells/append.rs:301", "tomlctl/src/review/store.rs:387", "tomlctl/src/review/query.rs:544", "tomlctl/src/review/add.rs:670", "tomlctl/src/review/cells/mod.rs:287", "tomlctl/src/review/cells/mod.rs:230"]
home = ""
class = "passed-over"
shipped = true
older = true
```

## Answer

The numbers are the order of the block above, most trouble first. Line numbers were read while milestone C's tasks 104 and 106 were still editing this folder, so match by symbol.

- **Behave differently now (1-5):** id lookups, the paths a fix edits, the lens test in `review stats`, a flow without a task store, and `proposal_at`.
- **A rule that will drift (6-24):** the worst are the cell's concern cap, the bookkeeping of a minted finding, the tier stamp, the flow test and the task rows read by hand.
- **A shared helper passed over (25-27):** union-find, `read_prose`, and five small ones.
- **Already owned by a pending row of milestone C:** 16 in part (task 110 takes triage and apply, not reproduce-status or select) and 5 in part (task 112 takes settle, not the digest). Task 104 takes the commit lookup, the ancestor test and the flow folder names, so those are not listed.
- **Already open in the flow's review store:** 5 (F458), 6 (F446), 7 (F461), 8 (F454), 10 (F466), 11 (F447), 14 (F453), 16 (F450), 17 (F459), 19 (F456, F457), 21 in part (F468), 24 (F465), 25 (F445), 27 in part (F460, F463).
- **Not in that store:** 1 beyond runs, 2, 3, 4, 9, 12, 13, 15, 18, 20, 22, 23, 26, and the rest of 21 and 27.

## Findings

- **Library/API or file**: tomlctl/src/review/store.rs:1507 `find_run`
- **Source**: tomlctl/src/review/cover.rs:218, settle.rs:305, add.rs:245 and escalation.rs:409 (validation); anchor.rs:63, reproduce.rs:342 and facade.rs:29 (not_found); query.rs:271, select.rs:169 and triage.rs:1006 (a stored run id, validation)
- **Evidence-grade**: high
- **Finding**: 1. Add `find_finding` and `find_cell` beside `find_run`, and use the three everywhere
- **Details**: `find_run` is the better copy: it answers `not_found` and names the store. A caller that branches on the error kind gets two answers for one mistake, and the test in review/mod.rs that every verb calls an unknown run `not_found` does not reach `review show --for finder`. Batch rows that gather reasons keep their own text.
- **Counter**: wrong if a caller relies on `validation` for an unknown cell or finding; no such test was looked for in tomlctl/tests.
- **Impact on plan / report**: changes the error kind users see from four verbs, so the fix's note must say so

- **Library/API or file**: tomlctl/src/review/select.rs:180 `TestGlobs::is_test_removal`
- **Source**: tomlctl/src/review/fields.rs:1458 `route` and schedule.rs:562 `edited` both add `fix_files`
- **Evidence-grade**: high
- **Finding**: 2. Put `edited` on `Finding` in store.rs and have selection, scheduling and the edit target at schedule.rs:739 read it
- **Details**: `schedule::edited` is the better copy, since it trims, drops repeats and counts `fix_files`. A `remove` cleanup whose test file is named only in `fix_files` goes to the verifier as a test removal, yet `review schedule --all` does not hold it back.
- **Counter**: select.rs:162 and the comment on `fix_files` in fields.rs both say `edited_paths` leaves `fix_files` out; that explains the helper, not why the hold should miss such a file.
- **Impact on plan / report**: `--all` holds back a few more findings

- **Library/API or file**: tomlctl/src/review/stats.rs:669 `by_lens`
- **Source**: tomlctl/src/review/catalogue.rs:1283 `is_lens_concern`, the recorded owner of this concern (O69)
- **Evidence-grade**: high
- **Finding**: 3. Call `is_lens_concern` in `by_lens`, and give catalogue.rs an `is_probe` for stats.rs:719 and fields.rs:1013
- **Details**: The catalogue's test is the better one, since it knows all three kinds of concern. Today a cell bound to `check:<id>` is tallied as a lens.
- **Counter**: wrong if the per-lens table is meant to show checks; review.md and tests/review_stats.rs were searched for `check:` and neither says so.
- **Impact on plan / report**: check rows leave `review stats --by lens`; ask whether they should be shown elsewhere

- **Library/API or file**: tomlctl/src/review/reproduce.rs:381 `milestone_fixes`
- **Source**: tomlctl/src/review/bounds.rs:56 and reconcile.rs:91
- **Evidence-grade**: high
- **Finding**: 4. One function in tasks/store.rs that loads a named flow's store or refuses a flow without one
- **Details**: reproduce.rs is the better copy, since it answers `not_found` and carries the path. The other two name the file in the text, which is worth keeping.
- **Counter**: other callers load a missing store on purpose as an empty one, so the function must be a second one, not a change to `load_store`.
- **Impact on plan / report**: two verbs change their error kind

- **Library/API or file**: tomlctl/src/review/digest.rs:256 `proposals`
- **Source**: tomlctl/src/review/settle.rs:398 `proposal_at`
- **Evidence-grade**: high
- **Finding**: 5. Have the digest take the date from settle.rs, whose `Deferred` it already reads
- **Details**: settle.rs is the better copy: it decides the age. A damaged date is printed by the digest as if it were good, beside an age that treats it as missing.
- **Counter**: printing the damaged text may help a reader find the fault; then the function returns both.
- **Impact on plan / report**: do it after task 112

- **Library/API or file**: tomlctl/src/review/catalogue.rs:895 `Catalogue::bind_cell`
- **Source**: tomlctl/src/review/cells/mod.rs:58 `per_cell_max`; the literal 3 at catalogue.rs:868, cells/propose.rs:444, 775 and 813, and fields.rs:588
- **Evidence-grade**: high
- **Finding**: 6. Move `per_cell_max` into catalogue.rs beside a constant for checks, and read both everywhere
- **Details**: `per_cell_max` is the better form, being named; the binder is the better place, since it refuses. Raising one copy alone makes the proposal offer cells the binder refuses.
- **Counter**: wrong if the proposer is meant to stay below the binder's cap; nothing says so.
- **Impact on plan / report**: no change in behaviour

- **Library/API or file**: tomlctl/src/review/add.rs:718 `finish_row`
- **Source**: tomlctl/src/review/triage.rs:1203 `finish_row`
- **Evidence-grade**: high
- **Finding**: 7. One function that stamps the shared fields, called by both, `needs-plan`
- **Details**: Neither is whole: add's handles `same_as`, suppression and the tier, triage's puts the source advisory first in `related`. Share only the common fields and the anchor. A field added to one copy is missing from findings minted by the other.
- **Counter**: wrong if the two mint paths are due to part further; escalation.rs already reuses triage's.
- **Impact on plan / report**: no change in behaviour

- **Library/API or file**: tomlctl/src/review/resolve.rs:519 `stamp_tier`
- **Source**: tomlctl/src/review/verdict.rs:433 and triage.rs:791
- **Evidence-grade**: high
- **Finding**: 8. Move `stamp_tier` into tier.rs and call it from the other two
- **Details**: `stamp_tier` is the better copy: it takes the store and an index, and says why a failure is dropped. The other two gather the same verdicts by hand.
- **Counter**: triage gathers the verdicts before it borrows the finding mutably, so its call has to move after the disposition.
- **Impact on plan / report**: no change in behaviour

- **Library/API or file**: tomlctl/src/review/cells/mod.rs:421 `flow_bound`
- **Source**: tomlctl/src/review/query.rs:456, add.rs:450 `flow_slug`, runs.rs:415 `plan_flow_slug`
- **Evidence-grade**: high
- **Finding**: 9. One method on `Target` giving the slug of a flow with a plan, which all four read
- **Details**: `add::flow_slug` with `store_slug` is the better base, since it also carries the plan-family test. `plan_flow_slug` compares paths instead and passes an error on where the others read it as no plan.
- **Counter**: runs.rs may want that error, though a slug that resolved to a store has already passed the same check.
- **Impact on plan / report**: no visible change expected

- **Library/API or file**: tomlctl/src/review/cells/propose.rs:219-295 `task_store_path`, `load_tasks`, `order_tasks`
- **Source**: tomlctl/src/review/add.rs:433 (the same `flows` test), schedule.rs:789 `reaches`, tasks/graph.rs:265 `closure_up`
- **Evidence-grade**: medium
- **Finding**: 10. Read the rows through `tasks::load_store`, and keep one walk over `needs`
- **Details**: The typed store is the better reader: it checks the version and the fields. `schedule::reaches` walks rows not minted yet, so it is the better home for a walk over a plain map if `Graph` cannot take them.
- **Counter**: `Graph` refuses a dangling edge or a cycle, which the proposal's walk tolerates; a damaged store would then stop a proposal.
- **Impact on plan / report**: a store the typed reader refuses becomes an error here

- **Library/API or file**: tomlctl/src/review/query.rs:472 `Within`
- **Source**: tomlctl/src/review/cells/mod.rs:107 `PathSet`
- **Evidence-grade**: high
- **Finding**: 11. Match `--in` with a `PathSet` of one entry, with a constructor that refuses a bad glob
- **Details**: `PathSet` is the better copy, since every slice is matched by it. `Within` has one thing worth keeping, the refusal of a glob that does not compile.
- **Counter**: none found; both trim, compile and test in the same way.
- **Impact on plan / report**: no change in behaviour

- **Library/API or file**: tomlctl/src/review/cells/slicing.rs:168 `by_kind`
- **Source**: tomlctl/src/review/cells/propose.rs:93 `single_kind_scope`
- **Evidence-grade**: high
- **Finding**: 12. One `reads(lens, kind)` that both call
- **Details**: The `match` on `lens.kinds` is the same. slicing.rs is the better copy, since it also asks whether the lens is a judgement one.
- **Counter**: the proposer calls its copy only for judgement lenses, so the shorter test is right there.
- **Impact on plan / report**: no change in behaviour

- **Library/API or file**: tomlctl/src/review/reconcile.rs:263 `is_own`
- **Source**: reconcile.rs:239 and 286, schedule.rs:1322 `live_task`, reproduce.rs:374 `milestone_fixes`
- **Evidence-grade**: medium
- **Finding**: 13. A method on the finding link that says whether it ties a finding of a store, by fixing, settling or either
- **Details**: No copy is better; each writes the store test and the id test. plan/next.rs reads the same links at lines 360-400 and could use it.
- **Counter**: the callers ask for different sides of the link, so the method needs that as an argument and may save little.
- **Impact on plan / report**: no change in behaviour

- **Library/API or file**: tomlctl/src/review/triage.rs:523 `picks_run`
- **Source**: tomlctl/src/review/digest.rs:504 `report_rows`
- **Evidence-grade**: high
- **Finding**: 14. A `Finding::in_run` in store.rs
- **Details**: The two tests agree, and triage's comment says it follows the report's. The report also drops superseded rows, which stays with it.
- **Counter**: none found.
- **Impact on plan / report**: no change in behaviour

- **Library/API or file**: tomlctl/src/review/survey.rs:563 `list_tracked`
- **Source**: tomlctl/src/review/cells/mod.rs:89 `list_tracked`; the split alone at bounds.rs:269, runs.rs:572 and 611, gate/base.rs:396, repo_files.rs:77, flow/tracking.rs:377, plan/task_check.rs:793
- **Evidence-grade**: high
- **Finding**: 15. Move `nul_split` from gate/base.rs to git_stdin.rs, and keep survey's `list_tracked`
- **Details**: survey's is the better listing, since it returns git's error; the proposal reads a failure as no files with `unwrap_or_default` at its call. gate's `nul_split` is the better split, being named and taking bytes.
- **Counter**: xtask/src/migrate/classify.rs splits the same way but is another crate.
- **Instances**: `split('\0')` and `b == 0` over tomlctl/src, glimpse/src and xtask/src; complete for those two spellings. Task 104 is editing git_stdin.rs and gate/base.rs.
- **Impact on plan / report**: no change in behaviour

- **Library/API or file**: tomlctl/src/review/reproduce.rs:312 `status`
- **Source**: tomlctl/src/review/triage.rs:472, apply.rs:188, select.rs:73; convert.rs:43 `distinct`
- **Evidence-grade**: high
- **Finding**: 16. Widen task 110 to reproduce-status and to `Selection::new`
- **Details**: triage's `distinct_ids` is the better copy, and task 110 moves it to review/mod.rs. The two left over trim and drop repeats in the same way.
- **Counter**: `Selection::new` does not refuse an empty list, so it needs the part without the refusal.
- **Impact on plan / report**: task 110's files grow by two

- **Library/API or file**: tomlctl/src/review/runs.rs:618 `changed_lines`
- **Source**: tomlctl/src/review/survey.rs:636 `line_count`
- **Evidence-grade**: high
- **Finding**: 17. Call `line_count`
- **Details**: The three lines are the same rule; the named one is better, and runs.rs already imports from survey.rs.
- **Counter**: none found.
- **Impact on plan / report**: no change in behaviour

- **Library/API or file**: tomlctl/src/review/catalogue.rs:1006 `attach_facets`
- **Source**: tomlctl/src/review/cells/propose.rs:306 `parse_lens_edits`; catalogue.rs:990 and 1227
- **Evidence-grade**: high
- **Finding**: 18. One function in catalogue.rs that returns the sign and the id, or none
- **Details**: The split and the sign test are word for word the same at 1006 and 306. The config reader at 990 skips a bad edit in silence, which `validate_config` reports.
- **Counter**: the refusals name different flags, so each caller keeps its own.
- **Impact on plan / report**: no change in behaviour

- **Library/API or file**: tomlctl/src/review/runs.rs:556 `project_layer_changes`
- **Source**: tomlctl/src/review/catalogue.rs:2150 `project_layer`; cover.rs:142 and target.rs:25; layout.rs:37
- **Evidence-grade**: high
- **Finding**: 19. Name the project lens folder in layout.rs, and give `RecordTarget::file` and `review cover` one source for the two record files
- **Details**: The guard in runs.rs watches a folder that catalogue.rs loads, so a rename in one leaves the change under review free to configure its own review. target.rs is the better copy for the record files.
- **Counter**: help texts and doc comments keep the spelled path.
- **Impact on plan / report**: no change in behaviour

- **Library/API or file**: tomlctl/src/review/stats.rs:778 `ceiling_overrides`
- **Source**: tomlctl/src/review/digest.rs:939 `coverage`; written at cells/append.rs:284
- **Evidence-grade**: high
- **Finding**: 20. One typed reader in store.rs beside the writer's five keys
- **Details**: Both walk the list and read integers through the same closure. The stats copy is a little better, being a function.
- **Counter**: two short readers may not be worth a type.
- **Impact on plan / report**: no change in behaviour

- **Library/API or file**: tomlctl/src/review/fields.rs:238 `OUTCOMES`
- **Source**: resolve.rs:80 `Outcome`; stats.rs:121 `AXES` and 124 `Axis`; cover.rs:68 `SEAL_STATUSES` and schema_out.rs:306
- **Evidence-grade**: high
- **Finding**: 21. Declare the outcomes and the axes with `str_enum!`, and have the schema read `SEAL_STATUSES`
- **Details**: `str_enum!` in fields.rs is the better form, since it makes the list, `parse` and `as_str` from one declaration. A stored outcome missing from `OUTCOMES` makes the whole store unreadable.
- **Counter**: `SEAL_STATUSES` is held to the enum by a unit test, so only its second copy is a fault. `BLOCKED_ON_FILTERS` has such a test too and is left out.
- **Impact on plan / report**: no change in behaviour

- **Library/API or file**: tomlctl/src/review/cells/append.rs:24 `context_free_variant`
- **Source**: tomlctl/src/review/cells/propose.rs:40 `CF_CONCERN`
- **Evidence-grade**: high
- **Finding**: 22. Use the constant; append.rs already imports from propose.rs
- **Details**: Changing the constant alone makes the append refuse the cells the proposal writes. The constant needs `pub(super)`.
- **Counter**: none found.
- **Impact on plan / report**: no change in behaviour

- **Library/API or file**: tomlctl/src/review/schema_out.rs:152 `property`
- **Source**: tomlctl/src/review/fields.rs:997 `validate_row`
- **Evidence-grade**: high
- **Finding**: 23. Hold the condition once, in fields.rs
- **Details**: The sentence is the same but for its first words, and it states a rule that `old_required` owns.
- **Counter**: none found.
- **Impact on plan / report**: no change in behaviour

- **Library/API or file**: tomlctl/src/review/triage.rs:100 `NOT_DEFER`
- **Source**: triage.rs:116 `NOT_CONVERT`, 134 `NOT_RUN`, 150 `NOT_ADDRESSED`
- **Evidence-grade**: high
- **Finding**: 24. Build the four from one list of mode flags less each companion's own
- **Details**: No list is better. The comment at triage.rs:98 says why clap needs conflicts, not why they are written four times; a new mode missing from one list is accepted beside a companion it should refuse.
- **Counter**: clap wants a static slice, so the lists need a const function or a macro, or a unit test in place of the merge.
- **Impact on plan / report**: no change in behaviour

- **Library/API or file**: tomlctl/src/review/stats.rs:1203 `cluster_root`
- **Source**: tomlctl/src/union_find.rs:5 `root` and `union`
- **Evidence-grade**: high
- **Finding**: 25. Delete it and call `root` and `union`
- **Details**: The bodies of `cluster_root` and `root` are the same. The shared `union` is better, since the lowest index wins whatever the order. The clusters are only counted, so the result is the same.
- **Counter**: none found.
- **Impact on plan / report**: no change in behaviour

- **Library/API or file**: tomlctl/src/review/verdict.rs:197 `single`
- **Source**: tomlctl/src/io.rs:460 `read_prose`, which six other review verbs call
- **Evidence-grade**: high
- **Finding**: 26. Read the rationale and the fix sketch with `read_prose`
- **Details**: `read_prose` is the better copy: it tags a missing file `not_found` and folds and trims by the same rule. A missing flag still gives none, which the row check then refuses.
- **Counter**: a blank value would be refused by its flag, before the other refusals of the row are gathered.
- **Impact on plan / report**: a blank rationale names its flag

- **Library/API or file**: tomlctl/src/review/runs.rs:304 `start`
- **Source**: time.rs:74; stats.rs:273 and io.rs:1989; cells/append.rs:301 and store.rs:387; query.rs:544 and add.rs:670; cells/mod.rs:287 and 230
- **Evidence-grade**: high
- **Finding**: 27. Five one-line swaps, each to the helper named second
- **Details**: `now_toml_datetime` prints the whole second in `Z` as the format at runs.rs:304 and 911 does; `run_waves` is `newest_wave` with 0 for none; `read_normalised` is the read in `excerpt`; `clean_path` is the closure at cells/mod.rs:287.
- **Counter**: `read_dir_sorted` skips an entry it cannot read where `sorted_entries` fails, and fails on a missing folder where `sorted_entries` gives none, so that swap needs a decision.
- **Impact on plan / report**: no change in behaviour, the folder listing apart

Coverage: read all production code in the 35 files of tomlctl/src/review and its cells folder; the inline test modules of the files over 200 lines were only listed by helper name, so a copy between two test modules may be missed. Checks run: `tomlctl owners list --touching tomlctl/src/review`, symbol searches with `rg` over tomlctl/src, glimpse/src and xtask/src, the U4 review findings in this folder and the rows of milestone C; nothing was built. Ruled out: `review::catalogue::Front`, `runs.rs::parse_signal` and `config_fields.rs` (different value types and refusals); `review::fields::compile`, `survey.rs::globset` and `repo_files.rs::compile_excludes` (each names its own source of the glob); the three identity-chain walks in digest.rs and resolve.rs (they ask different questions); the per-run catalogue caches in select, schedule, query and verdict (each treats a failed load differently); `DISPOSITIONS` in digest.rs (a chosen subset for the report); the read flags `ReadIntegrityArgs { false, false }`, written out all over the crate, which is a matter for the crate root.
