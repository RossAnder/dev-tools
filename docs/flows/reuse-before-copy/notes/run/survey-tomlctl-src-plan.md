Verdict: yes, 21 duplicates with no fix scheduled, four of which already behave differently; the worst is which paths a task holds, where `tomlctl/src/plan/view.rs:738` and `:782` ignore the folder rule of `tomlctl/src/plan/claims.rs:31`

```toml sources
read_at = "1abdb14d04d9dc7f246386a2ac399207f58a175b"
dirty = ["tomlctl/src/backlog/reconcile.rs", "tomlctl/src/flow/doctor.rs", "tomlctl/src/flow/init.rs", "tomlctl/src/gates_config.rs", "tomlctl/src/generated.rs", "tomlctl/src/layout.rs", "tomlctl/src/lib.rs", "tomlctl/src/plan/approve.rs", "tomlctl/src/plan/authored.rs", "tomlctl/src/plan/check.rs", "tomlctl/src/plan/checkpoint.rs", "tomlctl/src/plan/claims.rs", "tomlctl/src/plan/emit.rs", "tomlctl/src/plan/gate/list.rs", "tomlctl/src/plan/gate/record.rs", "tomlctl/src/plan/gate/verdict.rs", "tomlctl/src/plan/holders.rs", "tomlctl/src/plan/lane.rs", "tomlctl/src/plan/milestone.rs", "tomlctl/src/plan/next.rs", "tomlctl/src/plan/probes.rs", "tomlctl/src/plan/progress.rs", "tomlctl/src/plan/records.rs", "tomlctl/src/plan/request.rs", "tomlctl/src/plan/run_look.rs", "tomlctl/src/plan/run_notes.rs", "tomlctl/src/plan/run_visual.rs", "tomlctl/src/plan/store.rs", "tomlctl/src/plan/target.rs", "tomlctl/src/plan/task_check.rs", "tomlctl/src/plan/view.rs", "tomlctl/src/tasks/milestones.rs", "tomlctl/src/tasks/schema.rs"]

[[source]]
path = "tomlctl/src/plan/claims.rs"
line = 31
claim = "The one rule for which files entry owns a path; escapes, at line 19, says which paths leave the repository"

[[source]]
path = "tomlctl/src/plan/view.rs"
line = 738
claim = "Compares two rows' files for equality only; line 782 does the same, and lines 450, 459, 611 and 1299 hold other copies"

[[source]]
path = "tomlctl/src/plan/note_sources.rs"
line = 204
claim = "A second rule for a repo-relative path, over a second normaliser at line 195"

[[source]]
path = "tomlctl/src/generated.rs"
line = 312
claim = "canonical_path, the recorded owner of a path's canonical form"

[[source]]
path = "tomlctl/src/plan/run_look.rs"
line = 298
claim = "The shared readers of a --json payload: object_of, entries, word_of, text, text_or_empty, texts"

[[source]]
path = "tomlctl/src/plan/gate/record.rs"
line = 1222
claim = "parse_accept takes a null backlog, which text_or_empty refuses; line 333 repeats the base skip mark"

[[source]]
path = "tomlctl/src/plan/run_visual.rs"
line = 80
claim = "Writes object_of out by hand"

[[source]]
path = "tomlctl/src/plan/request.rs"
line = 357
claim = "Writes word_of out by hand, in other words"

[[source]]
path = "tomlctl/src/plan/authored.rs"
line = 86
claim = "Lists design files one level deep only; line 126 is one of the containment checks"

[[source]]
path = "tomlctl/src/plan/target.rs"
line = 461
claim = "Walks design files at every depth; lines 249 and 384 each resolve a target to its value"

[[source]]
path = "tomlctl/src/plan/store.rs"
line = 81
claim = "locate_brief, one containment check of an authored file; line 32 names plan.toml"

[[source]]
path = "tomlctl/src/plan/run_notes.rs"
line = 185
claim = "read_note, a second containment check with the same three answers"

[[source]]
path = "tomlctl/src/plan/probes.rs"
line = 178
claim = "Which premises get a probe line"

[[source]]
path = "tomlctl/src/plan/emit.rs"
line = 1397
claim = "Which premises must carry a verdict before a launch; line 512 is optional_plan and line 531 a handover filter"

[[source]]
path = "tomlctl/src/plan/checkpoint.rs"
line = 124
claim = "Upstream milestones at any distance; lines 36 and 38 repeat milestone state words"

[[source]]
path = "tomlctl/src/plan/check.rs"
line = 1804
claim = "Upstream milestones at any distance again; lines 426, 1001 and 1491 hold other copies"

[[source]]
path = "tomlctl/src/plan/check/serves.rs"
line = 48
claim = "A third copy of the ids of a milestone's rows"

[[source]]
path = "tomlctl/src/plan/milestone.rs"
line = 1005
claim = "One of three copies of dropping a gate's facts when the gate goes"

[[source]]
path = "tomlctl/src/plan/records.rs"
line = 180
claim = "One of three copies of the record batch loop"

[[source]]
path = "tomlctl/src/plan/next.rs"
line = 422
claim = "visual_passed, which repeats visual_ok_since at line 434; lines 33 and 34 repeat milestone state words"

[[source]]
path = "tomlctl/src/plan/task_check.rs"
line = 271
claim = "Writes optional_plan out by hand; line 39 repeats a tier word"

[[source]]
path = "tomlctl/src/plan/approve.rs"
line = 156
claim = "Filters undone handovers by hand; line 40 names both store files"

[[source]]
path = "tomlctl/src/layout.rs"
line = 27
claim = "Its module doc says every store name lives there; it holds review.toml and context.toml but not tasks.toml or plan.toml"

[[source]]
path = "tomlctl/src/tasks/milestones.rs"
line = 23
claim = "The milestone state words, private to the module"

[[source]]
path = "tomlctl/src/gates_config.rs"
line = 62
claim = "Tier::as_str, which spells the cheap tier"

[[source]]
path = "tomlctl/src/plan/holders.rs"
line = 77
claim = "Three config paths spelt out beside the CONFIG constants that hold them"

[[source]]
path = "tomlctl/src/tasks/schema.rs"
line = 74
claim = "MILESTONE_REF_PREFIX"

[[source]]
path = "claude/skills/tomlctl/references/plan-task-check.md"
line = 58
claim = "States why the build lock rule differs between kinds of check, so it is no duplicate"
```

```toml duplicates
[[duplicate]]
what = "Which files a task's entry holds: one rule gives a folder entry every path beneath it, two copies compare the paths for equality only"
copies = ["tomlctl/src/plan/claims.rs:31", "tomlctl/src/plan/view.rs:738", "tomlctl/src/plan/view.rs:782"]
home = "tomlctl/src/plan/claims.rs"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "Whether a written path is repo-relative, and its normal form: one copy refuses a doubled slash, an inner dot segment and any colon, the other takes them"
copies = ["tomlctl/src/plan/claims.rs:19", "tomlctl/src/generated.rs:312", "tomlctl/src/plan/note_sources.rs:195", "tomlctl/src/plan/note_sources.rs:204"]
home = "tomlctl/src/plan/claims.rs"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "Reading the --json payload of a plan verb: the object, a vocabulary word, a list of objects and an optional text, which takes null in one copy and refuses it in the other"
copies = ["tomlctl/src/plan/run_look.rs:298", "tomlctl/src/plan/run_look.rs:333", "tomlctl/src/plan/run_look.rs:352", "tomlctl/src/plan/gate/record.rs:1199", "tomlctl/src/plan/gate/record.rs:1206", "tomlctl/src/plan/gate/record.rs:1222", "tomlctl/src/plan/gate/record.rs:1244", "tomlctl/src/plan/run_visual.rs:80", "tomlctl/src/plan/request.rs:323", "tomlctl/src/plan/request.rs:357"]
home = "tomlctl/src/plan/run_look.rs"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "Which files are a flow's design files: one copy walks every folder under design, the other lists the top level only"
copies = ["tomlctl/src/plan/target.rs:461", "tomlctl/src/plan/authored.rs:86", "tomlctl/src/plan/authored.rs:199"]
home = "tomlctl/src/plan/authored.rs"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "Resolving an authored file and refusing one whose links lead out of the flow's docs directory"
copies = ["tomlctl/src/plan/store.rs:81", "tomlctl/src/plan/run_notes.rs:185", "tomlctl/src/plan/authored.rs:126", "tomlctl/src/plan/check.rs:331"]
home = "tomlctl/src/plan/store.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "Which premises can be checked now: a check to run, and at base or after a task that is done"
copies = ["tomlctl/src/plan/probes.rs:178", "tomlctl/src/plan/emit.rs:1397"]
home = "tomlctl/src/plan/probes.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "Following the upstream milestones to any distance"
copies = ["tomlctl/src/plan/checkpoint.rs:124", "tomlctl/src/plan/check.rs:1804"]
home = "tomlctl/src/tasks/milestones.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "Which store and reader answer for each kind of record target"
copies = ["tomlctl/src/plan/target.rs:249", "tomlctl/src/plan/target.rs:384"]
home = "tomlctl/src/plan/target.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "Whether a required section of the brief is empty"
copies = ["tomlctl/src/plan/check.rs:426", "tomlctl/src/plan/view.rs:1299"]
home = "tomlctl/src/plan/check.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "Dropping the probes, reruns and locks of a gate that a milestone no longer has, and recording the change"
copies = ["tomlctl/src/plan/milestone.rs:1005", "tomlctl/src/plan/milestone.rs:1032", "tomlctl/src/plan/milestone.rs:1059"]
home = "tomlctl/src/plan/milestone.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "The batch loop of the decision, contract and handover verbs, with the refusal of ids under --new"
copies = ["tomlctl/src/plan/records.rs:180", "tomlctl/src/plan/records.rs:330", "tomlctl/src/plan/records.rs:625"]
home = "tomlctl/src/plan/records.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "Whether a visual run of the milestone finished ok after a moment"
copies = ["tomlctl/src/plan/next.rs:422", "tomlctl/src/plan/next.rs:434"]
home = "tomlctl/src/plan/next.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "The names tasks.toml and plan.toml, spelt out beside constants that already hold them"
copies = ["tomlctl/src/lib.rs:85", "tomlctl/src/plan/store.rs:32", "tomlctl/src/plan/progress.rs:28", "tomlctl/src/plan/approve.rs:40", "tomlctl/src/tasks/store.rs:74", "tomlctl/src/tasks/remove.rs:81", "tomlctl/src/flow/init.rs:180", "tomlctl/src/flow/doctor.rs:297", "tomlctl/src/flow/doctor.rs:298", "tomlctl/src/agents/guard.rs:142", "tomlctl/src/backlog/reconcile.rs:619", "tomlctl/src/review/cells/propose.rs:222", "tomlctl/src/review/cover.rs:145", "tomlctl/src/review/runs.rs:419", "tomlctl/src/store_guard.rs:166", "tomlctl/src/store_guard.rs:169", "tomlctl/src/io.rs:861", "tomlctl/src/io.rs:862", "tomlctl/src/io.rs:913"]
home = "tomlctl/src/layout.rs"
class = "passed-over"
shipped = true
older = true

[[duplicate]]
what = "The words for a milestone's state in the schedule"
copies = ["tomlctl/src/tasks/milestones.rs:19", "tomlctl/src/tasks/milestones.rs:23", "tomlctl/src/tasks/milestones.rs:24", "tomlctl/src/plan/checkpoint.rs:36", "tomlctl/src/plan/checkpoint.rs:38", "tomlctl/src/plan/next.rs:33", "tomlctl/src/plan/next.rs:34"]
home = "tomlctl/src/tasks/milestones.rs"
class = "passed-over"
shipped = true
older = true

[[duplicate]]
what = "The words for a gate command's tier"
copies = ["tomlctl/src/gates_config.rs:62", "tomlctl/src/plan/gate/list.rs:36", "tomlctl/src/plan/gate/list.rs:37", "tomlctl/src/plan/gate/verdict.rs:29", "tomlctl/src/plan/gate/verdict.rs:30", "tomlctl/src/plan/task_check.rs:39"]
home = "tomlctl/src/gates_config.rs"
class = "passed-over"
shipped = true
older = true

[[duplicate]]
what = "The stored mark of a failure no base rerun can answer"
copies = ["tomlctl/src/plan/gate/list.rs:33", "tomlctl/src/plan/gate/record.rs:333"]
home = "tomlctl/src/plan/schema.rs"
class = "passed-over"
shipped = true
older = true

[[duplicate]]
what = "The ids of a milestone's rows, ascending and once each"
copies = ["tomlctl/src/plan/check.rs:1491", "tomlctl/src/plan/check.rs:1001", "tomlctl/src/plan/check/serves.rs:48"]
home = "tomlctl/src/plan/check.rs"
class = "passed-over"
shipped = true
older = true

[[duplicate]]
what = "Loading the flow's plan store, or none when the flow has no plan.toml"
copies = ["tomlctl/src/plan/emit.rs:512", "tomlctl/src/plan/task_check.rs:271"]
home = "tomlctl/src/plan/store.rs"
class = "passed-over"
shipped = true
older = true

[[duplicate]]
what = "The handovers not yet done"
copies = ["tomlctl/src/plan/view.rs:459", "tomlctl/src/plan/view.rs:450", "tomlctl/src/plan/view.rs:611", "tomlctl/src/plan/approve.rs:156", "tomlctl/src/plan/emit.rs:531"]
home = "tomlctl/src/plan/schema.rs"
class = "passed-over"
shipped = true
older = true

[[duplicate]]
what = "The key a milestone goes by in the change trail and in a review target"
copies = ["tomlctl/src/tasks/schema.rs:74", "tomlctl/src/plan/lane.rs:183", "tomlctl/src/plan/milestone.rs:45", "tomlctl/src/plan/target.rs:152", "tomlctl/src/plan/target.rs:238", "tomlctl/src/review/target.rs:47"]
home = "tomlctl/src/tasks/schema.rs"
class = "passed-over"
shipped = true
older = true

[[duplicate]]
what = "The paths of the project configs a task may be given"
copies = ["tomlctl/src/plan/holders.rs:77", "tomlctl/src/ui_capture.rs:13", "tomlctl/src/generated.rs:16", "tomlctl/src/gates_config.rs:22"]
home = "tomlctl/src/plan/holders.rs"
class = "passed-over"
shipped = true
older = true
```

## Answer

Twenty-one duplicates, all in shipped code, numbered below in the order of the block.

- **Already differ (1 to 4):** which files a task holds, what a repo-relative path is, how a `--json` payload is read, and which files are design files.
- **Written twice (5 to 12):** the containment check, checkable premises, upstream milestones, a target's value, empty brief sections, a gone gate's facts, the record batch loop, and a visual run since a moment.
- **A helper or constant passed over (13 to 21):** store file names, state words, tier words, the `skip` mark, a milestone's row ids, `optional_plan`, `undone_handovers`, the milestone key, and the config paths.

1 and 5 matter most: 1 can leave a decision out of a worker's page, and 5 is a safety check kept in four places.
Left out because milestone C already schedules them: the git helpers and the latest implement run (task 104) and a milestone's files (task 109, `gate/list.rs:66` and `gate/record.rs:1482`).
Task 104 was editing this folder during the survey, so re-read each line number before use.
The weakest are 12, 16, 18 and 21, a few lines each.

## Findings

**1. Which files a task holds**

- **Library/API or file**: `tomlctl/src/plan/view.rs:738` `bind_names`; `:782` `latest_earlier_holder`; `tomlctl/src/plan/claims.rs:31` `owns`
- **Source**: the three bodies, and the module doc of `claims.rs`, "The one rule for which task owns a path"
- **Evidence-grade**: high
- **Finding**: `view.rs` compares two entries with `normal_path` equality, so a row holding a folder and a row holding a file in it do not count as sharing it.
- **Details**: A decision bound to the task holding `src/` is then not shown to a later task holding `src/a.rs`. The path branch of the same function, at line 755, does use `claims::owns` both ways. The better copy is `claims.rs`: use `overlaps` at 738 and `owns` at 782.
- **Counter**: Nothing in the code or the function's doc says exact files were meant; a stated wish to match exact files only would make this deliberate.
- **Impact on plan / report**: fix row; files `view.rs` and its test.

**2. A repo-relative path**

- **Library/API or file**: `tomlctl/src/plan/note_sources.rs:195` `normalise`, `:204` `is_safe_relative`; `tomlctl/src/plan/claims.rs:19` `escapes`; `tomlctl/src/generated.rs:312` `canonical_path`
- **Source**: the four bodies; owner entry O67 for the canonical form
- **Evidence-grade**: high
- **Finding**: `src//a.rs` or `src/./a.rs` in a note's sources is refused as not repo-relative, while every other reader folds it and takes it.
- **Details**: The better copies are `escapes` and `canonical_path`, which are newer and have the most users. `note_sources` also needs its own test for an empty path.
- **Counter**: `is_safe_relative` refuses any `:`, which keeps an odd inline match out; that part may have to stay beside the shared rule.
- **Impact on plan / report**: fix row; file `note_sources.rs`.

**3. Reading a `--json` payload**

- **Library/API or file**: `tomlctl/src/plan/run_look.rs:298` `object_of`, `:333` `word_of`, `:352` `text_or_empty`; `tomlctl/src/plan/gate/record.rs:1198` `parse_accept`; `tomlctl/src/plan/run_visual.rs:79` and `tomlctl/src/plan/request.rs:322` `parse_payload`
- **Source**: the bodies side by side
- **Evidence-grade**: high
- **Finding**: `plan run gate --accept` takes `"backlog": null`, `plan run look` refuses it, and an unknown word is refused in three wordings.
- **Details**: `run_visual.rs`, `request.rs` and `record.rs` already import `check_keys`, `text` and `entries` from `run_look.rs` but write the object and the word readers out. The better copies are those in `run_look.rs`; keep null as absent, since refusing it would take an accepted input away.
- **Counter**: Task 106 of milestone C, in progress, edits the same files to share refusal wording and may cover part of this.
- **Impact on plan / report**: fix row after task 106; files `run_look.rs`, `run_visual.rs`, `request.rs`, `gate/record.rs`.

**4. A flow's design files**

- **Library/API or file**: `tomlctl/src/plan/authored.rs:86` `classify`, `:199` `candidates`; `tomlctl/src/plan/target.rs:461` `design_files`
- **Source**: the bodies; `check::design_path` (`check.rs:331`) takes nested paths too
- **Evidence-grade**: high
- **Finding**: A file at `design/flow/api.md` can be cited, reviewed and digested, yet the authored listing that glimpse shows leaves it out and refuses to read it.
- **Details**: The test at `target.rs:749` builds exactly that nested file. The better copy is `design_files`; `authored.rs` should list what it returns and accept it in `classify`.
- **Counter**: No flow in the repository holds a nested design `.md` today, so nobody has been misled yet.
- **Impact on plan / report**: fix row; files `authored.rs`, `target.rs`.

**5. Staying inside the docs directory**

- **Library/API or file**: `tomlctl/src/plan/store.rs:81` `locate_brief`; `tomlctl/src/plan/run_notes.rs:185` `read_note`; `tomlctl/src/plan/authored.rs:126` `resolve`; `tomlctl/src/plan/check.rs:331` `design_path`
- **Source**: the four bodies
- **Evidence-grade**: high
- **Finding**: Four copies each resolve a path and test it against the anchor; a fix to one leaves the others open.
- **Details**: `locate_brief` and `read_note` are line for line the same rule with the same three answers. One `locate(authored, relative)` in `store.rs`, giving absent, outside or the real path, serves all four. `authored.rs` has its own anchor at line 116, built from a root it is given, because glimpse calls it for a repository that is not the process's own.
- **Counter**: If the shared function cannot take the root as an argument, `authored.rs` has to stay apart.
- **Impact on plan / report**: fix row; files `store.rs`, `run_notes.rs`, `authored.rs`, `check.rs`.

**6. Checkable premises**

- **Library/API or file**: `tomlctl/src/plan/probes.rs:178` `premise_skip_reason`; `tomlctl/src/plan/emit.rs:1397` `checkable`
- **Source**: both bodies
- **Evidence-grade**: high
- **Finding**: One decides which premises are probed and the other which must have been probed; if they part, a launch is refused for a verdict no probe can give.
- **Details**: `checkable` is `premise_skip_reason(..).is_none()`. The better copy is in `probes.rs`, since it also says why.
- **Counter**: They agree today on every case read.
- **Impact on plan / report**: fix row; file `emit.rs`.

**7. Upstream milestones**

- **Library/API or file**: `tomlctl/src/plan/checkpoint.rs:124` `all_upstream`; `tomlctl/src/plan/check.rs:1804` `reach` in `milestone_order_findings`
- **Source**: both walks over `milestones::upstream`
- **Evidence-grade**: high
- **Finding**: The same walk is written twice over the map `tasks/milestones.rs` returns.
- **Details**: The better copy is `all_upstream`, already a named function; move it beside `upstream`.
- **Counter**: None of the two has diverged.
- **Impact on plan / report**: fix row; files `checkpoint.rs`, `check.rs`, `tasks/milestones.rs`.

**8. A target's value**

- **Library/API or file**: `tomlctl/src/plan/target.rs:249` `current`, `:384` `record_digest`
- **Source**: both matches over `RecordTarget`
- **Evidence-grade**: high
- **Finding**: A new kind of target must be added to both, or a review edit and its digest read different things.
- **Details**: They differ only in what a missing record gives: an error or `None`. One lookup returning an option, with `current` adding the error, serves both.
- **Counter**: `current` keeps the reader's own error for an unknown task ref, which the shared lookup must not lose.
- **Impact on plan / report**: fix row; file `target.rs`.

**9. Empty brief sections**

- **Library/API or file**: `tomlctl/src/plan/check.rs:426` `section_has_content`; `tomlctl/src/plan/view.rs:1299` `empty_sections`
- **Source**: both bodies
- **Evidence-grade**: high
- **Finding**: `plan check` finds the section through `Outline::section` and `plan view` through `sections_titled`; both then call `body_is_filled`.
- **Details**: `empty_sections` promises "the required sections `plan check` would report empty". Move it to `check.rs` and let `brief_findings` use it.
- **Counter**: Both take the first heading of that title, so they agree on the briefs read.
- **Impact on plan / report**: fix row; files `check.rs`, `view.rs`.

**10. A gone gate's facts**

- **Library/API or file**: `tomlctl/src/plan/milestone.rs:1005`, `:1032`, `:1059` in `patch_milestone`
- **Source**: the three `else if` branches
- **Evidence-grade**: high
- **Finding**: The same filter, swap and change row is written for probes, reruns and locks.
- **Details**: One helper taking the list, the gates and a way to read each entry's gate serves all three. No copy is better.
- **Counter**: A helper that needs many arguments would read worse than the copies.
- **Impact on plan / report**: cleanup row; file `milestone.rs`.

**11. The record batch loop**

- **Library/API or file**: `tomlctl/src/plan/records.rs:180` `decide`, `:330` `contract`, `:625` `handover_set`
- **Source**: the three bodies
- **Evidence-grade**: high
- **Finding**: Loading rows, refusing ids under `--new`, collecting `ids` and `updated` and printing them is written three times.
- **Details**: They differ in the noun, the heading looked up and the upsert called. No copy is better.
- **Counter**: The handover verb reads the task ids first, which stays outside the shared part.
- **Impact on plan / report**: cleanup row; file `records.rs`.

**12. A visual run since a moment**

- **Library/API or file**: `tomlctl/src/plan/next.rs:422` `visual_passed`, `:434` `visual_ok_since`
- **Source**: both bodies
- **Evidence-grade**: high
- **Finding**: `visual_passed` is `visual_ok_since` with the moment optional.
- **Details**: Let `visual_ok_since` take an optional moment and have `visual_passed` call it.
- **Counter**: None found; the two sit side by side, so drift is unlikely.
- **Impact on plan / report**: cleanup row; file `next.rs`.

**13. Store file names**

- **Library/API or file**: `tomlctl/src/lib.rs:85` `SNAPSHOT_INPUTS`; `tomlctl/src/plan/store.rs:32`; `tomlctl/src/plan/progress.rs:28`; `tomlctl/src/plan/approve.rs:40`
- **Source**: `rg` for the two quoted names and for the constants, over `tomlctl/src`, `xtask/src` and `glimpse/src`
- **Evidence-grade**: high
- **Finding**: `layout.rs` says every store name lives there, and `tasks.toml` and `plan.toml` do not.
- **Details**: `progress.rs` spells one name and takes the other from `SNAPSHOT_INPUTS[0]`. Add both names to `layout.rs` beside `REVIEW_STORE_FILE` and build `SNAPSHOT_INPUTS` from them.
- **Counter**: Milestone C's task on `layout.rs` covered the folder names only; if it was widened, this is done.
- **Instances**: the 19 sites of the block, test modules left out, plus `xtask/src/migrate/apply.rs:339` and `:348`, `xtask/src/migrate/classify.rs:203` and `glimpse/src/source/scan.rs:158`; sweeps `"tasks\.toml"` and `"plan\.toml"`; incomplete (≥23), since names inside longer texts were not swept.
- **Impact on plan / report**: fix row; the files listed.

**14. State words**

- **Library/API or file**: `tomlctl/src/tasks/milestones.rs:19`; `tomlctl/src/plan/checkpoint.rs:36`; `tomlctl/src/plan/next.rs:33`
- **Source**: the constants
- **Evidence-grade**: high
- **Finding**: The words are private where they are decided, so two readers spell them again; a renamed state would make `plan next` skip it silently.
- **Details**: Make them visible, or give `MilestoneState` an enum. The better copy is `tasks/milestones.rs`.
- **Counter**: The state is printed, so its words are unlikely to change.
- **Impact on plan / report**: fix row; the three files.

**15 and 16. Tier words and the `skip` mark**

- **Library/API or file**: `tomlctl/src/plan/gate/list.rs:33`, `:36`; `tomlctl/src/plan/gate/verdict.rs:29`; `tomlctl/src/plan/gate/record.rs:333`; `tomlctl/src/plan/task_check.rs:39`; `tomlctl/src/gates_config.rs:62`
- **Source**: the constants, and `SETUP_TIER` in `gates_config.rs:33`
- **Evidence-grade**: high
- **Finding**: `task` is defined three times, `cheap` twice beside `Tier::as_str`, and the stored `skip` mark twice.
- **Details**: The tiers belong beside `SETUP_TIER`, the mark beside `HELD_JUDGEMENT` in `schema.rs`. No copy is better.
- **Counter**: `SKIP_KEY` in `record.rs:68` is a row's key, not this mark, and stays.
- **Impact on plan / report**: one fix row; the files listed and `schema.rs`.

**17. A milestone's row ids**

- **Library/API or file**: `tomlctl/src/plan/check.rs:1491` `milestone_members`, `:1001` `members`; `tomlctl/src/plan/check/serves.rs:48` `rows`
- **Source**: the three bodies, which are the same
- **Evidence-grade**: high
- **Finding**: Two closures repeat a helper already visible to both.
- **Details**: `check/surfaces.rs` already imports it. The better copy is `milestone_members`.
- **Counter**: None found.
- **Impact on plan / report**: fix row; files `check.rs`, `check/serves.rs`.

**18. The optional plan store**

- **Library/API or file**: `tomlctl/src/plan/emit.rs:512` `optional_plan`; `tomlctl/src/plan/task_check.rs:271`
- **Source**: both bodies
- **Evidence-grade**: high
- **Finding**: `task_check::run` writes the helper out.
- **Details**: `optional_plan` is already `pub(super)`; `store.rs` is where the other loaders are.
- **Counter**: None found.
- **Impact on plan / report**: fix row; files `task_check.rs`, `emit.rs`, `store.rs`.

**19. Undone handovers**

- **Library/API or file**: `tomlctl/src/plan/view.rs:459` `undone_handovers`; `:450`, `:611`; `tomlctl/src/plan/approve.rs:156`; `tomlctl/src/plan/emit.rs:531`
- **Source**: `rg` for the filter over `tomlctl/src/plan`
- **Evidence-grade**: high
- **Finding**: Four sites filter by hand beside the helper, two of them in its own file.
- **Details**: `approve.rs` also repeats the printed fields of `view.rs:476`, adding `blocks`. A method on `PlanStore` is the natural place.
- **Counter**: Each filter is one line, so only a change to what counts as done would hurt.
- **Impact on plan / report**: fix row; the three files and `schema.rs`.

**20. The milestone key**

- **Library/API or file**: `tomlctl/src/plan/target.rs:152`, `:238`; `tomlctl/src/plan/lane.rs:183`; `tomlctl/src/plan/milestone.rs:45`; `tomlctl/src/review/target.rs:47`; `tomlctl/src/tasks/schema.rs:74`
- **Source**: `rg` for `MILESTONE_REF_PREFIX` and `"milestone:`
- **Evidence-grade**: high
- **Finding**: `target.rs` spells the prefix out, and three sites build the key by hand.
- **Details**: `lane.rs` has the helper, `milestone_ref`, private to it; move it beside the constant.
- **Counter**: The prefix in `target.rs` is the target grammar, which could be held apart from the trail's key; `review/target.rs` already uses one for the other.
- **Impact on plan / report**: fix row; the files listed.

**21. Config paths**

- **Library/API or file**: `tomlctl/src/plan/holders.rs:77` `DECLARED_CONFIGS`; `CONFIG` in `tomlctl/src/ui_capture.rs:13`, `tomlctl/src/generated.rs:16` and `tomlctl/src/gates_config.rs:22`
- **Source**: the constants
- **Evidence-grade**: high
- **Finding**: The list spells three paths whose modules already export them.
- **Details**: The list itself stays in `holders.rs` and is built from the three constants. `design::CONFIG` is not on it; whether it should be is a separate question.
- **Counter**: None found.
- **Impact on plan / report**: fix row; file `holders.rs`.

Coverage: an index of every function and constant of the folder was read, and a repeated-window scan (four lines, comments and test modules left out) was run over it, `tomlctl/src`, `glimpse/src`, `xtask` and `statusline/src`. Read in full outside their tests: `authored.rs`, `run_look.rs`, `run_visual.rs`, `holders.rs`, `check/surfaces.rs`, `check/serves.rs` and `schedule.rs`. Every other file was read in part, where the index, the scan or a sweep pointed; least of `page.rs`, `schema.rs`, `critique.rs`, `surface_brief.rs` and `run_report.rs`, so a copy inside one function there may be missed. Checked: the owner entries touching the folder, `duplicates-C.md` and the open rows of milestone C. No build or test was run. Ruled out: the build lock rule of `task_check.rs`, which differs by kind of check as `plan-task-check.md` states; the plan records in `glimpse/src/model/plan.rs`, which read a snapshot leniently on purpose, as their module doc says; `looked_at` and `baseline_failure_accepted`, which treat a vetoed decision differently by design; `holders::closure` and `drop_dependents`, which walk different edges for stated reasons; the three `record` functions of `probes.rs`, whose shared steps are already helpers and whose refusals differ; and the reads that build `strict_read: false` by hand, two plain fields with no helper to pass over.
