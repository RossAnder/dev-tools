Verdict: Yes, 15 duplicates that no store records yet, 4 of them already behaving differently; the worst is whether a row's edits are in the tree uncommitted, which `plan drift` (`tomlctl/src/plan/drift.rs:390`) and the lane check (`tomlctl/src/tasks/schema.rs:581`) answer differently.

```toml sources
read_at = "2c15f6b91dc1a5fcdd4a7be5703a2e2c9923623a"
dirty = ["tomlctl/src/git_stdin.rs", "tomlctl/src/plan/check.rs", "tomlctl/src/plan/checkpoint.rs", "tomlctl/src/plan/emit.rs", "tomlctl/src/plan/gate/list.rs", "tomlctl/src/plan/lane.rs", "tomlctl/src/plan/probes.rs", "tomlctl/src/plan/store.rs", "tomlctl/src/plan/target.rs", "tomlctl/src/review/fields.rs", "tomlctl/src/review/schedule.rs", "tomlctl/src/review/tier.rs", "tomlctl/src/tasks/schema.rs", "tomlctl/src/tasks/show.rs", "tomlctl/src/tasks/update.rs"]

[[source]]
path = "tomlctl/src/plan/drift.rs"
line = 390
claim = "own_work counts a row by status or by any agent; refuse_unresolved at line 75 runs git cat-file"

[[source]]
path = "tomlctl/src/tasks/schema.rs"
line = 581
claim = "is_started counts only a plan worker's uncommitted row; its test at line 2030 leaves out an orchestrator row; Accept, with expected_s, starts at line 245"

[[source]]
path = "tomlctl/src/plan/lane.rs"
line = 588
claim = "the lane check uses is_started"

[[source]]
path = "tomlctl/src/plan/task_check.rs"
line = 296
claim = "--list numbers every check, the deferred ones included; is_reproduce_status is at line 544"

[[source]]
path = "tomlctl/src/plan/gate/run_dir.rs"
line = 205
claim = "entry_id is the id a run's entry and script get"

[[source]]
path = "claude/skills/tomlctl/references/plan-task-check.md"
line = 78
claim = "a deferred check is recorded with no id, since it gets no script"

[[source]]
path = "tomlctl/src/plan/gate/record.rs"
line = 860
claim = "check_file_safe, the milestone id rule of a gate log; evaluate_proofs looks up an accept entry at line 653"

[[source]]
path = "tomlctl/src/plan/probes.rs"
line = 325
claim = "gate_row_key, the milestone id rule of a probe row"

[[source]]
path = "tomlctl/src/plan/milestone.rs"
line = 580
claim = "plan milestone add checks only that the id is not empty; milestone_edit settles a review edit at line 1363"

[[source]]
path = "claude/workflows/implement-milestone.js"
line = 36
claim = "the milestone id pattern of the Workflow scripts, with no dot and no underscore"

[[source]]
path = "tomlctl/src/plan/store.rs"
line = 268
claim = "entry_matches leaves out expected_s; accept_target_ref is at line 249, the finding words at lines 313 and 317"

[[source]]
path = "tomlctl/src/tasks/show.rs"
line = 224
claim = "accept_json writes every field of an accept entry, expected_s included"

[[source]]
path = "tomlctl/src/review/schedule.rs"
line = 1140
claim = "mints the anchor and reproduce check texts, also at lines 1201 and 1209"

[[source]]
path = "tomlctl/src/plan/emit.rs"
line = 55
claim = "ANCHOR_CHECK, one of the readers of the minted text; dispatched_files filters runs at line 1063"

[[source]]
path = "tomlctl/src/plan/check.rs"
line = 783
claim = "a second reader of the anchor text, with the --gone suffix at line 781"

[[source]]
path = "tomlctl/src/plan/checkpoint.rs"
line = 198
claim = "the filter for unskipped implement runs, again at line 236; failed_gate_rounds keeps the highest seq at line 416"

[[source]]
path = "tomlctl/src/plan/run_report.rs"
line = 205
claim = "the same run filter; rerecords at line 169 does not leave out skipped runs; parse_row at line 621"

[[source]]
path = "tomlctl/src/plan/gate/list.rs"
line = 495
claim = "accept_of_source; owned_commands does the same lookup at line 763; latest_run is at line 603"

[[source]]
path = "tomlctl/src/plan/run_visual.rs"
line = 204
claim = "check_looks looks up an accept entry"

[[source]]
path = "tomlctl/src/review/tier.rs"
line = 262
claim = "the same lookup from a row ref"

[[source]]
path = "tomlctl/src/plan/target.rs"
line = 76
claim = "parse is the reader of a review target"

[[source]]
path = "tomlctl/src/plan/approve.rs"
line = 436
claim = "refuse_uncommitted runs its own git status; review_edits reads a target prefix at line 190"

[[source]]
path = "tomlctl/src/plan/worktree.rs"
line = 23
claim = "git_status takes extra flags and paths, and status_entries at line 43 reads its output"

[[source]]
path = "tomlctl/src/git_stdin.rs"
line = 121
claim = "commit_of answers whether a rev names a commit"

[[source]]
path = "tomlctl/src/plan/records.rs"
line = 511
claim = "record_edit settles a review edit; vocab_value is at line 137"

[[source]]
path = "tomlctl/src/tasks/update.rs"
line = 1668
claim = "review_edit settles a review edit, beside ReviewEditOutcome at line 1501"

[[source]]
path = "tomlctl/src/review/fields.rs"
line = 55
claim = "Kind, with Severity just below it, holds the finding words"

[[source]]
path = "tomlctl/src/plan/commit_paths.rs"
line = 60
claim = "run and, at line 112, ignored build the same changed map and Work"
```

```toml duplicates
[[duplicate]]
what = "Whether a row has been worked and its edits are not committed yet"
copies = ["tomlctl/src/plan/drift.rs:390", "tomlctl/src/tasks/schema.rs:581"]
home = "tomlctl/src/tasks/schema.rs"
class = "differs"
shipped = true
older = true
own = false

[[duplicate]]
what = "The c<n> id of a task's check"
copies = ["tomlctl/src/plan/task_check.rs:296", "tomlctl/src/plan/gate/run_dir.rs:205"]
home = "tomlctl/src/plan/gate/run_dir.rs"
class = "differs"
shipped = true
older = true
own = false

[[duplicate]]
what = "Which characters a milestone id may hold"
copies = ["tomlctl/src/plan/gate/record.rs:860", "tomlctl/src/plan/probes.rs:325", "claude/workflows/implement-milestone.js:36"]
home = "tomlctl/src/plan/milestone.rs"
class = "differs"
shipped = true
older = true
own = false

[[duplicate]]
what = "The list of an accept entry's fields, when a written entry is compared with the stored one"
copies = ["tomlctl/src/plan/store.rs:268", "tomlctl/src/tasks/show.rs:224"]
home = "tomlctl/src/tasks/show.rs"
class = "differs"
shipped = true
older = true
own = false

[[duplicate]]
what = "The text of the minted anchor and reproduce checks, and how a reader recognises it"
copies = ["tomlctl/src/review/schedule.rs:1140", "tomlctl/src/review/schedule.rs:1201", "tomlctl/src/review/schedule.rs:1209", "tomlctl/src/plan/emit.rs:55", "tomlctl/src/plan/check.rs:781", "tomlctl/src/plan/task_check.rs:544"]
home = "tomlctl/src/review/schedule.rs"
class = "rule-twice"
shipped = true
older = true
own = false

[[duplicate]]
what = "A milestone's implement runs that were not skipped"
copies = ["tomlctl/src/plan/checkpoint.rs:198", "tomlctl/src/plan/checkpoint.rs:236", "tomlctl/src/plan/emit.rs:1063", "tomlctl/src/plan/run_report.rs:205"]
home = "tomlctl/src/plan/checkpoint.rs"
class = "rule-twice"
shipped = true
older = true
own = false

[[duplicate]]
what = "The accept entry a task and an index name"
copies = ["tomlctl/src/plan/gate/list.rs:495", "tomlctl/src/plan/gate/list.rs:763", "tomlctl/src/plan/gate/record.rs:653", "tomlctl/src/plan/run_visual.rs:204", "tomlctl/src/review/tier.rs:262"]
home = "tomlctl/src/tasks/schema.rs"
class = "rule-twice"
shipped = true
older = true
own = false

[[duplicate]]
what = "Whether a whole-value review edit is already made, stale or to be written"
copies = ["tomlctl/src/tasks/update.rs:1668", "tomlctl/src/plan/records.rs:511", "tomlctl/src/plan/milestone.rs:1363"]
home = "tomlctl/src/tasks/update.rs"
class = "rule-twice"
shipped = true
older = true
own = false

[[duplicate]]
what = "The changed paths and the milestone's work, read from git status"
copies = ["tomlctl/src/plan/commit_paths.rs:60", "tomlctl/src/plan/commit_paths.rs:112"]
home = "tomlctl/src/plan/commit_paths.rs"
class = "rule-twice"
shipped = true
older = true
own = false

[[duplicate]]
what = "What a review target points at"
copies = ["tomlctl/src/plan/store.rs:249", "tomlctl/src/plan/approve.rs:190", "tomlctl/src/plan/target.rs:76"]
home = "tomlctl/src/plan/target.rs"
class = "passed-over"
shipped = true
older = true
own = false

[[duplicate]]
what = "The git status read and its entries"
copies = ["tomlctl/src/plan/approve.rs:436", "tomlctl/src/plan/worktree.rs:23"]
home = "tomlctl/src/plan/worktree.rs"
class = "passed-over"
shipped = true
older = true
own = false

[[duplicate]]
what = "Whether a rev names a commit in the repository"
copies = ["tomlctl/src/plan/drift.rs:75", "tomlctl/src/git_stdin.rs:121"]
home = "tomlctl/src/git_stdin.rs"
class = "passed-over"
shipped = true
older = true
own = false

[[duplicate]]
what = "The words for a finding's kind and severity"
copies = ["tomlctl/src/plan/store.rs:313", "tomlctl/src/review/fields.rs:55"]
home = "tomlctl/src/review/fields.rs"
class = "passed-over"
shipped = true
older = true
own = false

[[duplicate]]
what = "The last gate run of a round"
copies = ["tomlctl/src/plan/checkpoint.rs:416", "tomlctl/src/plan/gate/list.rs:603"]
home = "tomlctl/src/plan/gate/list.rs"
class = "passed-over"
shipped = true
older = true
own = false

[[duplicate]]
what = "Reading a word from a fixed list in an NDJSON row, and refusing an unknown one"
copies = ["tomlctl/src/plan/run_report.rs:621", "tomlctl/src/plan/records.rs:137"]
home = "tomlctl/src/plan/records.rs"
class = "passed-over"
shipped = true
older = true
own = false
```

## Answer

Fifteen duplicates are new to the stores, most trouble first in the block and in the records below.

- **Already differ (1 to 4):** a worked row, a check's id, a milestone id's characters, an accept entry's fields.
- **One rule written more than once (5 to 9):** the anchor check text, unskipped implement runs, the accept entry lookup, settling a review edit, a milestone's changed work.
- **A helper passed over (10 to 15):** review targets, `git status`, commit lookup, finding words, the last gate run, vocabulary words.
- **Do first:** 1, 2, 5 and 7. 1 needs a decision on rows the orchestrator worked; 2 is small; 5 can break without an error; 7 has five copies.
- **Left out of the block, already recorded and still open:** backlog B-f13c941c, with B-62ebe0e5, B-cebe2fa5 and B-1d0029b2, and in the `reuse-before-copy` review store F290, F322 to F325, F328 to F330, F332 to F335, F337 to F342, F378, F381, F382, F384, F393, F394, F396 to F398, F402, F404, F405, F411, F413, F414 and F430. The user chose on 2026-12-28 to leave these, so do not raise them again.
- **Related known item:** B-735e8b0b, the milestone id that Workflows refuse, is fixed by the home named in 3.

## Findings

### 1. A worked row whose edits are uncommitted

- **Library/API or file**: `tomlctl/src/plan/drift.rs:390` `own_work`; `tomlctl/src/tasks/schema.rs:581` `TaskRow::is_started`
- **Source**: both bodies, and the test at `tomlctl/src/tasks/schema.rs:2030`
- **Evidence-grade**: high
- **Finding**: Two rules say whether a row's edits are in the tree uncommitted, and they disagree on a row no plan worker did; keep one in `tasks/schema.rs`.
- **Details**: `own_work` takes a row that is done, in progress, failed or parked, or that names any agent, with no commit. `is_started` takes only a row whose agent is a plan worker, and its test asserts that an `orchestrator` row is not started. So `plan drift` takes such a row's files as the run's own work while the lane check (`tomlctl/src/plan/lane.rs:588`) does not count the row unless it was dispatched. `is_started` is the better home, being documented and tested, but its narrower answer is not proven right for drift.
- **Counter**: If drift must cover orchestrator rows and the lane must not, these are two questions, and the fix is to name them apart side by side.
- **Impact on plan / report**: settle the orchestrator row first, then move `own_work` onto the shared method.

### 2. The id of a task's check

- **Library/API or file**: `tomlctl/src/plan/task_check.rs:296`; `tomlctl/src/plan/gate/run_dir.rs:205` `entry_id`
- **Source**: both bodies; `claude/skills/tomlctl/references/plan-task-check.md:26` and `:78`
- **Evidence-grade**: high
- **Finding**: `plan task-check --list` can print another id than the run gives the same check; use `entry_id` and count only the checks that run.
- **Details**: `--list` numbers all checks, the deferred ones included. The run writes only the checks it runs and numbers those, and records a deferred check with no id. After a deferred check, each later id in the list is one too high. `entry_id` is the better copy, since the scripts and logs are named by it.
- **Counter**: If nothing ever matches a listed id with a run's id, the difference is only cosmetic.
- **Impact on plan / report**: one small task in `task_check.rs`, with a test that lists a deferred check before one that runs.

### 3. The characters of a milestone id

- **Library/API or file**: `tomlctl/src/plan/gate/record.rs:860` `check_file_safe`; `tomlctl/src/plan/probes.rs:325` `gate_row_key`; `claude/workflows/implement-milestone.js:36` `MILESTONE_ID`
- **Source**: the three bodies; `tomlctl/src/plan/milestone.rs:580`, which checks only that the id is not empty
- **Evidence-grade**: high
- **Finding**: Three rules for one id disagree, and the verb that stores the id applies none; check it once in `plan milestone add`.
- **Details**: The gate log rule refuses a leading dot, the probe rule allows it, and the Workflow pattern allows no dot or underscore at all. The Workflow pattern is the better rule, since an id it refuses cannot be run. The scripts must keep their own copy because they cannot call the crate.
- **Counter**: If stored flows hold ids with a dot or underscore that must stay editable, the strict rule can apply to new ids only.
- **Instances**: `MILESTONE_ID` also in `claude/workflows/ui-directions.js:36`, `review-pipeline.js:83`, `plan-prove.js:20` and `implement-visual.js:35`; swept with `rg MILESTONE_ID`-style patterns over `claude/workflows/*.js`; complete.
- **Impact on plan / report**: this is also the fix for B-735e8b0b, so use that item.

### 4. The fields of an accept entry when compared

- **Library/API or file**: `tomlctl/src/plan/store.rs:268` `entry_matches`; `tomlctl/src/tasks/show.rs:224` `accept_json`
- **Source**: both bodies and the struct at `tomlctl/src/tasks/schema.rs:245`
- **Evidence-grade**: medium
- **Finding**: `entry_matches` says it compares every field a written entry carries but leaves out `expected_s`; compare against `accept_json` instead of a second hand-kept list.
- **Details**: Two entries that differ only in `expected_s` count as the same one when `plan/store.rs:179` ties an applied review edit to a stored entry. `accept_json` already lists every field. It leaves out empty ones, so the comparison must read an absent key as empty.
- **Counter**: Entries alike in all but `expected_s` are rare, so the effect today may be nil.
- **Impact on plan / report**: small; low urgency.

### 5. The minted anchor and reproduce check texts

- **Library/API or file**: `tomlctl/src/review/schedule.rs:1140`, `:1201`, `:1209`; `tomlctl/src/plan/emit.rs:55`; `tomlctl/src/plan/check.rs:781`; `tomlctl/src/plan/task_check.rs:544`
- **Source**: the six sites
- **Evidence-grade**: high
- **Finding**: The command texts are built in one file and recognised by separate literals in three others; put the texts and their recognisers together in `review/schedule.rs`.
- **Details**: A change to the minted wording would compile and leave the readers matching nothing: a started row's own anchor would read as a false premise, a removal would be probed twice, and the task check would run a check that must wait. `is_reproduce_status` is the better reader, since it compares words and not a prefix with exact spaces.
- **Counter**: Tests that run a scheduled fix through all three readers would catch a drift; I did not look for one.
- **Impact on plan / report**: one task over four files.

### 6. A milestone's unskipped implement runs

- **Library/API or file**: `tomlctl/src/plan/checkpoint.rs:198`, `:236`; `tomlctl/src/plan/emit.rs:1063`; `tomlctl/src/plan/run_report.rs:205`
- **Source**: the four filters
- **Evidence-grade**: high
- **Finding**: One filter is written four times; give `checkpoint.rs` one iterator over these runs and use it in all four.
- **Details**: `checkpoint.rs` already owns the milestone's latest implement run. `rerecords` (`run_report.rs:169`) filters by the step alone, so a skipped run started after the report counts there as a new launch; decide whether that is meant when moving it.
- **Counter**: `duplicates.rs` and `progress.rs` also leave out abandoned runs on purpose, so they must not join.
- **Impact on plan / report**: one small task.

### 7. The accept entry a task and an index name

- **Library/API or file**: `tomlctl/src/plan/gate/list.rs:495` `accept_of_source`, `:763`; `tomlctl/src/plan/gate/record.rs:653`; `tomlctl/src/plan/run_visual.rs:204`; `tomlctl/src/review/tier.rs:262`
- **Source**: the five sites
- **Evidence-grade**: high
- **Finding**: Row, then spec, then entry by index is spelled out five times; make it one method of the task `Store` in `tasks/schema.rs`.
- **Details**: `accept_of_source` is the best copy because it is the only one with a name, but it also parses its source string. The method should take a task id and an index, and `accept_of_source` should call it. `tier.rs` starts from a row ref, so it uses only the second half.
- **Counter**: `check_looks` needs the row on its own for its milestone refusal, so it saves less.
- **Impact on plan / report**: one task; F381 covers another function of `list.rs` and stays apart.

### 8. Settling a whole-value review edit

- **Library/API or file**: `tomlctl/src/tasks/update.rs:1668`; `tomlctl/src/plan/records.rs:511`; `tomlctl/src/plan/milestone.rs:1363`
- **Source**: the three blocks
- **Evidence-grade**: high
- **Finding**: "Equal to the new value is already made, else not equal to the expected one is stale, else write" is written three times; put it beside `ReviewEditOutcome` in `tasks/update.rs`.
- **Details**: The order matters, since an edit applied twice must report already made and not stale. The task and record copies first bring both values to their stored form, and the milestone copy compares them as given. The task copy is the better one, as its whole-value and list forms stand together.
- **Counter**: The shared part is about six lines, so the gain is one place for the order and little else.
- **Impact on plan / report**: optional small task.

### 9. The changed work of a milestone

- **Library/API or file**: `tomlctl/src/plan/commit_paths.rs:60`, `:112`
- **Source**: both blocks
- **Evidence-grade**: high
- **Finding**: `run` and `ignored` build the same status map and `Work`; one helper in the same file can return it.
- **Details**: The copies are equal, so neither is better.
- **Counter**: `Work` borrows from the status text, so the helper must take that text or own it.
- **Impact on plan / report**: only worth doing with other work in the file.

### 10. Reading a review target

- **Library/API or file**: `tomlctl/src/plan/store.rs:249` `accept_target_ref`; `tomlctl/src/plan/approve.rs:190`; `tomlctl/src/plan/target.rs:76` `parse`
- **Source**: the three bodies
- **Evidence-grade**: high
- **Finding**: Two places cut a target string by hand where `target::parse` returns it typed; match on the parsed target.
- **Details**: `parse` is the better one: it checks the ref, the field and the index, while `accept_target_ref` accepts anything after an opening bracket. `target.rs:633` also cuts a `handover:` prefix, but from a key and in the owning file.
- **Counter**: `parse` can refuse an old stored target, so callers must treat a refusal as no match.
- **Impact on plan / report**: one small task.

### 11. Approve's own `git status`

- **Library/API or file**: `tomlctl/src/plan/approve.rs:436` `refuse_uncommitted`; `tomlctl/src/plan/worktree.rs:23` `git_status`
- **Source**: both bodies
- **Evidence-grade**: high
- **Finding**: `plan approve` runs and splits `git status` itself, though `git_status` takes extra flags and paths; call it and read it with `status_entries`.
- **Details**: The worktree copy is better: it reads NUL-separated entries and takes each path as a name, while approve reads lines, in which git quotes unusual paths. `commit_paths.rs` already calls the helper.
- **Counter**: Approve prints git's lines as they are, so its message must be rebuilt from the code and the path.
- **Impact on plan / report**: one small task, which can go with 12.

### 12. Whether a commit resolves

- **Library/API or file**: `tomlctl/src/plan/drift.rs:75` `refuse_unresolved`; `tomlctl/src/git_stdin.rs:121` `commit_of`
- **Source**: both bodies; `drift.rs:119` already calls `commit_of`
- **Evidence-grade**: high
- **Finding**: `refuse_unresolved` asks git through `cat-file` for what `commit_of` answers; call `commit_of` and keep the refusal's message.
- **Details**: `commit_of` is the better one, since it states how it treats an ambiguous abbreviation and an odd rev.
- **Counter**: `rev-parse` and `cat-file -e` could differ on a damaged object store; I did not test that.
- **Impact on plan / report**: one small task.

### 13. The finding words

- **Library/API or file**: `tomlctl/src/plan/store.rs:313`, `:317`; `tomlctl/src/review/fields.rs:55` `Kind`, with `Severity` below it
- **Source**: both files
- **Evidence-grade**: high
- **Finding**: `is_gate_risk` compares the strings `defect`, `critical` and `major`, though the review types hold those words; parse them as `Kind` and `Severity`.
- **Details**: The typed copy is better, because a renamed word would then fail to compile. `tomlctl/src/plan/close.rs:21` also spells three `FindingStatus` words, though its choice of the three is its own rule.
- **Counter**: The words are a stored format and hardly ever change.
- **Impact on plan / report**: minor.

### 14. The last gate run of a round

- **Library/API or file**: `tomlctl/src/plan/checkpoint.rs:416` in `failed_gate_rounds`; `tomlctl/src/plan/gate/list.rs:603` `latest_run`
- **Source**: both bodies; the owners list gives this question to `gate/list.rs`
- **Evidence-grade**: high
- **Finding**: `failed_gate_rounds` keeps the highest `seq` of each round by hand; collect the rounds and call `latest_run`.
- **Details**: `latest_run` is the recorded owner. The answers differ only if two runs of a round share a `seq`: the hand-written loop keeps the first and `latest_run` the last.
- **Counter**: The loop answers all rounds in one pass, which a call per round does not.
- **Impact on plan / report**: minor.

### 15. An unknown word in an NDJSON row

- **Library/API or file**: `tomlctl/src/plan/run_report.rs:621` `parse_row`; `tomlctl/src/plan/records.rs:137` `vocab_value`
- **Source**: both bodies
- **Evidence-grade**: high
- **Finding**: `parse_row` repeats the read and the refusal of `vocab_value` for its `kind`; make the helper visible and call it.
- **Details**: `vocab_value` is the better one, being generic over the vocabulary with the same message.
- **Counter**: `parse_row` uses the raw word in a later message, which the parsed kind would have to supply.
- **Impact on plan / report**: minor.

Coverage: the non-test code of most files in `tomlctl/src/plan` was read in full or nearly so, among them page.rs up to its figure helpers. Not read or read only in part: `check.rs` from about 1230 to 1890, `records.rs` after 700, the row readers and writers in the middle of `schema.rs`, `origin.rs`, `schedule.rs`, `dispatch.rs`, and `check/case_collision.rs`, `git_index.rs` and `serves.rs`, so a copy there can be missing. Checks run: `tomlctl owners list --touching tomlctl/src/plan`, a script for repeated line windows over the Rust sources, `rg` sweeps for git calls, status words, ids, target prefixes and command texts, and every anchor above read again before writing. The working tree held unfinished work, so lines can move. No build or test was run. Ruled out: glimpse's lenient plan reader (made for another purpose); `checkpoint::is_ancestor`, the path rules and the containment checks (refuted before as F392, F408 and F409); the round's accept lookup in `emit.rs:820` and `gate/verdict.rs:299` (one gives commands, the other a standing); the refusals of an unknown surface (B-1d0029b2 is left by choice); the warning findings `check.rs` builds as plain struct literals (no rule in them); the store readers and writers in the schema files (one per record, with different fields).
