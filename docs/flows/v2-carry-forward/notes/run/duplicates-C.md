Verdict: Nine duplicates, eight in shipped code and one in tests; seven have a copy this change wrote, and the two to fix first are which finished plan runs `review_delta` reads (`tomlctl/src/review/runs.rs:485`, `tomlctl/src/plan/store.rs:329`) and whether a change-log entry was written while a run was going (`tomlctl/src/plan/checkpoint.rs:625`, `tomlctl/src/plan/lane.rs:331`).

```toml sources
read_at = "2c15f6b91dc1a5fcdd4a7be5703a2e2c9923623a"
dirty = ["tomlctl/src/gate/run_list.rs", "tomlctl/src/plan/checkpoint.rs", "tomlctl/src/plan/emit.rs", "tomlctl/src/plan/next.rs", "tomlctl/src/plan/store.rs", "tomlctl/src/plan/target.rs", "tomlctl/src/review/reproduce.rs", "tomlctl/src/review/runs.rs", "tomlctl/src/review/store.rs", "tomlctl/src/review/tier.rs", "tomlctl/tests/plan_next.rs", "tomlctl/tests/plan_probes.rs"]

[[source]]
path = "tomlctl/src/review/runs.rs"
line = 485
claim = "start_digest gathers the digests of the finished plan-family runs, each with its cover, from the loaded review store."

[[source]]
path = "tomlctl/src/plan/store.rs"
line = 329
claim = "plan_review_state gathers the same list from plan_family's runs, in a loop and a second collect."

[[source]]
path = "tomlctl/src/review/store.rs"
line = 1453
claim = "plan_family filters the plan-family runs and says which finished, so the review store module already owns both conditions."

[[source]]
path = "tomlctl/src/plan/checkpoint.rs"
line = 625
claim = "departs asks whether a change entry was written between the start and the finish of an elaborate run; written_after at 467 is the strict later-than test."

[[source]]
path = "tomlctl/src/plan/lane.rs"
line = 331
claim = "written_within asks whether a stamp lies in a run's window, counting an open run as still going."

[[source]]
path = "tomlctl/src/plan/next.rs"
line = 392
claim = "added_after spells the same strict later-than test on a change entry inline; fixed_findings at 350 collects the findings a milestone's rows fix, by store."

[[source]]
path = "tomlctl/src/gate/run_list.rs"
line = 494
claim = "head_blobs parses git ls-tree -r -z --full-tree into path and blob id; hex at 575 is a private lowercase hex encoder that content_digest also calls."

[[source]]
path = "tomlctl/src/review/survey.rs"
line = 578
claim = "read_tree runs the same ls-tree command and splits each entry into mode, id and path."

[[source]]
path = "tomlctl/src/integrity.rs"
line = 56
claim = "hex_lower is the crate-wide lowercase hex encoder."

[[source]]
path = "tomlctl/src/gate/base.rs"
line = 147
claim = "Encodes a digest prefix as lowercase hex inline; tomlctl/src/gate/run.rs:165 does the same."

[[source]]
path = "tomlctl/src/review/tier.rs"
line = 190
claim = "integrity() returns ReadIntegrityArgs with both checks off, as unverified_read() at tomlctl/src/review/runs.rs:430 does."

[[source]]
path = "tomlctl/src/cli/types/shared.rs"
line = 127
claim = "Defines ReadIntegrityArgs, with no constructor for the both-off value; the owner record names this file for the integrity flags."

[[source]]
path = "tomlctl/src/plan/target.rs"
line = 622
claim = "removed_surfaces takes a milestone target apart by its text; parse at 153 and Display at 236 own that form."

[[source]]
path = "tomlctl/src/plan/emit.rs"
line = 1004
claim = "milestone_units collects the findings a milestone's rows fix by store, giving a shared one to the highest-id row."

[[source]]
path = "tomlctl/src/review/reproduce.rs"
line = 379
claim = "milestone_fixes collects the findings a milestone's rows fix in one store, in row order."

[[source]]
path = "tomlctl/tests/plan_next.rs"
line = 82
claim = "check_premises emits the premise script, runs it under bash and records its capture."

[[source]]
path = "tomlctl/tests/plan_probes.rs"
line = 1600
claim = "run_text runs a script under bash with the same three git variables removed; recorded_trees at 1768 emits, runs and records a premise script."
```

```toml duplicates
[[duplicate]]
what = "which runs' digests the review delta is measured against: finished plan-family runs holding a plan_digest, in stored order, each with its cover"
copies = ["tomlctl/src/review/runs.rs:485", "tomlctl/src/plan/store.rs:329"]
home = "tomlctl/src/review/store.rs"
class = "rule-twice"
shipped = true
older = true
own = true

[[duplicate]]
what = "whether a change-log entry was written while a run was going, from its start to its finish"
copies = ["tomlctl/src/plan/checkpoint.rs:625", "tomlctl/src/plan/lane.rs:331"]
home = "tomlctl/src/plan/lane.rs"
class = "rule-twice"
shipped = true
older = true
own = true

[[duplicate]]
what = "whether a change-log entry was written after a given time, an entry with no readable time counting as not"
copies = ["tomlctl/src/plan/checkpoint.rs:467", "tomlctl/src/plan/next.rs:396"]
home = "tomlctl/src/tasks/schema.rs"
class = "rule-twice"
shipped = true
older = true
own = true

[[duplicate]]
what = "reading git ls-tree -r -z --full-tree into each file's path and blob id"
copies = ["tomlctl/src/gate/run_list.rs:494", "tomlctl/src/review/survey.rs:583"]
home = "tomlctl/src/git_stdin.rs"
class = "rule-twice"
shipped = true
older = true
own = true

[[duplicate]]
what = "the findings a milestone's rows fix, by review store, read from the finding links"
copies = ["tomlctl/src/plan/next.rs:350", "tomlctl/src/plan/emit.rs:1004", "tomlctl/src/review/reproduce.rs:379"]
home = "tomlctl/src/tasks/schema.rs"
class = "rule-twice"
shipped = true
older = true
own = false

[[duplicate]]
what = "a named function returning the read integrity flags with both checks off"
copies = ["tomlctl/src/review/runs.rs:430", "tomlctl/src/review/tier.rs:190"]
home = "tomlctl/src/cli/types/shared.rs"
class = "passed-over"
shipped = true
older = true
own = true

[[duplicate]]
what = "the text form of a milestone target, milestone:<id>.<field>, taken apart by hand beside its parser"
copies = ["tomlctl/src/plan/target.rs:622", "tomlctl/src/plan/target.rs:153"]
home = "tomlctl/src/plan/target.rs"
class = "passed-over"
shipped = true
older = true
own = true

[[duplicate]]
what = "encoding bytes as lowercase hex"
copies = ["tomlctl/src/gate/run_list.rs:575", "tomlctl/src/gate/base.rs:147", "tomlctl/src/gate/run.rs:165", "tomlctl/src/integrity.rs:56"]
home = "tomlctl/src/integrity.rs"
class = "passed-over"
shipped = true
older = true
own = false

[[duplicate]]
what = "a test helper that emits the premise script, runs it under bash with the git variables removed and records its capture"
copies = ["tomlctl/tests/plan_next.rs:82", "tomlctl/tests/plan_probes.rs:1600", "tomlctl/tests/plan_probes.rs:1768"]
home = "tomlctl/tests/common/mod.rs"
class = "other"
shipped = false
older = true
own = true
```

## Answer

1. **Runs the delta reads.** `runs.rs:485-490` and `plan/store.rs:329-347`. Home: a method in `review/store.rs`. Better: `runs.rs`, one borrowing chain.
2. **Written while a run was going.** `checkpoint.rs:625-633` and `lane.rs:331-343`. Home: `lane.rs`. Better: `lane.rs`, which handles an open run and an unreadable start.
3. **Written after a time.** `checkpoint.rs:467-473` and `next.rs:396-401`. Home: a method on `Change` in `tasks/schema.rs`. Better: `checkpoint.rs`, already a named function.
4. **`git ls-tree` listing.** `run_list.rs:494-508` and `survey.rs:583-601`. Home: `git_stdin.rs`. Better: `head_blobs`, whose parse stands alone.
5. **Findings a milestone's rows fix.** `next.rs:350-368`, `emit.rs:1004-1046`, `reproduce.rs:379-411`. Home: `tasks/schema.rs`. Better: `next.rs`. All older than this change.
6. **Both integrity flags off.** `runs.rs:430-435` and `tier.rs:190-195`. Home: `cli/types/shared.rs`. Better: `unverified_read`, for its name.
7. **Milestone target text.** `target.rs:622-627` beside `parse` at `target.rs:153-166`. Better: `parse`.
8. **Lowercase hex.** `run_list.rs:575`, `base.rs:147`, `run.rs:165` and `integrity.rs:56`. Better: `hex_lower`. All older than this change.
9. **Test script runner.** `plan_next.rs:82-104` and `plan_probes.rs:1600-1618`, `1768-1801`. Better: `run_text`, which checks the script's exit. Agreeing test copies may stay.

Engine pages outside this change now disagree with it, but pending tasks 24, 25 and 28 already rewrite them, so they are not in the block; the last record lists them.

## Findings

- **Library/API or file**: tomlctl/src/review/runs.rs:485 `start_digest`
- **Source**: tomlctl/src/plan/store.rs:329 `plan_review_state`; tomlctl/src/review/store.rs:1453 `plan_family`
- **Evidence-grade**: high
- **Finding**: Give the review store one method that yields the finished plan runs' digests with their covers, and have both callers of `review_delta` use it
- **Details**: Both keep plan-family runs with a non-empty `finished` and a `plan_digest`, and pair each with `plan_cover()`. This change had to edit both to add the cover. `plan stage` reads one and `run start` with `recheck_scope=delta` the other, so a rule changed in one alone would make a re-check cover other records than the delta shown.
- **Counter**: wrong if the two were meant to select different runs; both feed `review_delta` and neither comment says so.
- **Instances**: runs.rs:`start_digest`, plan/store.rs:`plan_review_state`; swept `review_delta`, `plan_digest` and `plan_cover`; complete
- **Impact on plan / report**: a fix touches review/store.rs, review/runs.rs and plan/store.rs

- **Library/API or file**: tomlctl/src/plan/checkpoint.rs:625 `departs`
- **Source**: tomlctl/src/plan/lane.rs:331 `written_within`
- **Evidence-grade**: high
- **Finding**: Have `departs` call `written_within`, made visible to its sibling module
- **Details**: `departs` counts an open run as no window, and since it compares options, an unreadable `started` counts as before every entry. `written_within` counts an open run as still going and an unreadable start as no window. The first difference cannot show today: `WorkLeft::of` leaves out a milestone with an open elaborate run. `written_within` starts from `digest_at` when a run has one, else from `started`.
- **Counter**: wrong if an elaborate run could carry a `digest_at` later than its start; that field was not traced through every writer of a run.
- **Impact on plan / report**: a fix touches checkpoint.rs and lane.rs; lane.rs is outside this change

- **Library/API or file**: tomlctl/src/plan/checkpoint.rs:467 `written_after`
- **Source**: tomlctl/src/plan/next.rs:392 `added_after`
- **Evidence-grade**: high
- **Finding**: Move `written_after` to `Change` and call it from `added_after`
- **Details**: Both read `change.at` through `instant` and compare with a strict `>`. This change pulled the test out of `respecified` into a function and left the inline one in `next.rs`. `lane.rs:324` `written_since` is not a copy: it is `>=` on purpose, since its window opens after the last entry.
- **Counter**: small enough that leaving it costs little; the next change to how an undated entry counts is what would split them.
- **Impact on plan / report**: a fix touches tasks/schema.rs, checkpoint.rs and next.rs

- **Library/API or file**: tomlctl/src/gate/run_list.rs:494 `head_blobs`
- **Source**: tomlctl/src/review/survey.rs:583 `read_tree`
- **Evidence-grade**: high
- **Finding**: Put one parser of the `ls-tree` listing, giving mode, id and path, in `git_stdin.rs`, beside `numstat_files`
- **Details**: The command flags and the tab and space splitting are the same. The callers differ in what they keep: `read_tree` takes regular files only and skips a malformed entry, while `head_blobs` takes every mode and gives up on one. Share the parse and leave those choices with the callers. `review/bounds.rs:271` lists names only and is apart.
- **Counter**: wrong if a shared parser would need a switch for the malformed case; returning an option per entry avoids one.
- **Instances**: run_list.rs:`head_blobs`, survey.rs:`read_tree`; swept `"ls-tree"`; complete
- **Impact on plan / report**: a fix touches git_stdin.rs, run_list.rs and survey.rs

- **Library/API or file**: tomlctl/src/plan/next.rs:350 `fixed_findings`
- **Source**: tomlctl/src/plan/emit.rs:1004 `milestone_units`; tomlctl/src/review/reproduce.rs:379 `milestone_fixes`
- **Evidence-grade**: medium
- **Finding**: Read a milestone's fixed findings from the links in one `Store` method
- **Details**: The walk is older than this change, which added the same defects-only filter after each of the three, through the one `is_reproduced`. `milestone_units` also gives a shared finding to the highest-id row, which stays its own. The filters treat an unknown finding differently on purpose: `plan next` counts it as a defect so that the reproduce step runs and reports the stale link.
- **Counter**: wrong if the grouping by row leaves too little to share with `milestone_units`; then only the other two are copies.
- **Impact on plan / report**: not this change's own; suited to the cleanup round

- **Library/API or file**: tomlctl/src/review/runs.rs:430 `unverified_read`
- **Source**: tomlctl/src/review/tier.rs:190 `integrity`; tomlctl/src/cli/types/shared.rs:127 `ReadIntegrityArgs`
- **Evidence-grade**: high
- **Finding**: Make it one constructor on `ReadIntegrityArgs` and drop both functions
- **Details**: The bodies are identical. The same literal is also written inline in shipped code of the review module at facade.rs:22, bounds.rs:63 and store.rs:1455, and in target.rs:249, 299 and 470.
- **Counter**: wrong if a reader is meant to choose each flag at its site; none of the sites above says so.
- **Instances**: the sites above; swept `verify_integrity: false`; incomplete (≥8), since the hits in other modules were not each read
- **Impact on plan / report**: the two functions are the fix; the inline sites can follow or wait

- **Library/API or file**: tomlctl/src/plan/target.rs:622 `removed_surfaces`
- **Source**: tomlctl/src/plan/target.rs:153 `parse`
- **Evidence-grade**: high
- **Finding**: Match `RecordTarget::Milestone` with field `surfaces` from `parse(key)` in place of stripping the prefix and suffix
- **Details**: `milestone_digest`, written in the same change, does use `parse(key)` on digest keys. `parse` accepts the key, since `surfaces` is in `milestone::REVIEW_FIELDS`. The prefix built at line 625 to find another key of the milestone can use the same parse.
- **Counter**: wrong if a stored digest may hold a key `parse` now refuses that must still count; a `surfaces` key is not one.
- **Impact on plan / report**: one function in one file

- **Library/API or file**: tomlctl/src/gate/run_list.rs:575 `hex`
- **Source**: tomlctl/src/integrity.rs:56 `hex_lower`
- **Evidence-grade**: high
- **Finding**: Call `hex_lower` in the gate module and delete `hex`
- **Details**: The output is the same. `content_digest` is a new caller of the private one. `base.rs:147` and `run.rs:165` format a digest prefix inline.
- **Counter**: none of the copies is this change's own, so it may wait for the cleanup round.
- **Instances**: run_list.rs:`hex`, base.rs:147, run.rs:165; swept `{b:02x}` and `fn hex`; complete
- **Impact on plan / report**: no change to behaviour

- **Library/API or file**: claude/skills/implement-engine/references/apply-rows.md:77, 87, 132, 162 and 183
- **Source**: claude/skills/tomlctl/references/plan-engine.md:368; `tomlctl tasks show 24,25,28 --slug v2-carry-forward`
- **Evidence-grade**: medium
- **Finding**: Engine pages that disagree with this change are held by pending tasks; add no fix row for them here
- **Details**: apply-rows.md still gives units a `route` and says every finding is reproduced, and run-milestone.md:244 still wants a verdict at `HEAD` (task 28). open-and-challenge.md:81 still counts six brief sections (task 24). approve.md:50 still tells a spent re-check without leaving out `recheck_milestone` rows (task 25).
- **Counter**: wrong if one of those tasks is dropped. Task 28's text names the premise step and the reproduce words but not run-milestone.md:244 itself, though it holds that file.
- **Impact on plan / report**: check these lines when milestone D is done

Coverage: read the whole diff of tomlctl/src, tomlctl/tests, the claude references and the README, and shared-code.md in full; no listed file is untracked. Ran `tomlctl owners list` with every changed path, `rg` sweeps for the helpers above, and one `tomlctl sweep` for stale wording, whose coverage was incomplete because binary files were skipped. No build or test was run. Ruled out: `tree_digest` and `content_digest`, which answer different questions and share `dirty_listing`; `backlog::touches` and `claims::overlaps`, both older and reused as they are; `Run::text` and `Finding::text`, since only the first drops an empty string; `empty_sections` and `premises_to_run`, where this change left one version; the lists of user-owned brief sections, which agree.
