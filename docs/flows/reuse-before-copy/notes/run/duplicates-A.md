Verdict: yes, fifteen duplicates, none of which behaves differently today; the clearest are the run-note path (`tomlctl/src/plan/view/usable.rs:142`), the parent-folder rule (`tomlctl/src/review/bounds.rs:250`), a milestone's first launch (`tomlctl/src/plan/duplicates.rs:250`) and the gate test inside `duplicates_owed` (`tomlctl/src/plan/next.rs:524`)

```toml sources
read_at = "d4f979cfe109604affcbb4cfb2dd8882be269ed2"
dirty = [
  "claude/skills/tomlctl/references/owners.md",
  "claude/skills/tomlctl/references/plan-duplicates.md",
  "claude/skills/tomlctl/references/plan-engine.md",
  "claude/skills/tomlctl/references/plan-next.md",
  "claude/skills/tomlctl/references/plan-run.md",
  "claude/skills/tomlctl/references/plan-store.md",
  "claude/skills/tomlctl/references/plan.md",
  "tomlctl/src/plan/check.rs",
  "tomlctl/src/plan/checkpoint.rs",
  "tomlctl/src/plan/duplicates.rs",
  "tomlctl/src/plan/next.rs",
  "tomlctl/src/plan/note_sources.rs",
  "tomlctl/src/plan/critique.rs",
  "tomlctl/src/plan/origin.rs",
  "tomlctl/src/plan/run_duplicates.rs",
  "tomlctl/src/plan/run_note.rs",
  "tomlctl/src/plan/run_notes.rs",
  "tomlctl/src/plan/schema.rs",
  "tomlctl/src/plan/schema_duplicates.rs",
  "tomlctl/src/plan/stage.rs",
  "tomlctl/src/plan/view/usable.rs",
  "tomlctl/src/review/bounds.rs",
  "tomlctl/src/review/schedule.rs",
  "tomlctl/src/tasks/precedent.rs",
  "tomlctl/src/time.rs",
  "tomlctl/tests/plan_duplicates.rs",
  "tomlctl/tests/plan_run_records.rs",
]

[[source]]
path = "tomlctl/src/plan/view/usable.rs"
line = 142
claim = "Builds a task's run-note path and its docs/flows prefix by hand"

[[source]]
path = "tomlctl/src/plan/run_notes.rs"
line = 111
claim = "Builds the same run-note path"

[[source]]
path = "tomlctl/src/plan/claims.rs"
line = 149
claim = "FlowPaths already holds the run notes directory"

[[source]]
path = "tomlctl/src/review/bounds.rs"
line = 250
claim = "folder_of restates the parent-folder rule with `.` for the root"

[[source]]
path = "tomlctl/src/review/cells/mod.rs"
line = 166
claim = "parent_dir, the existing helper"

[[source]]
path = "tomlctl/src/review/survey.rs"
line = 576
claim = "A second, older parent_dir"

[[source]]
path = "tomlctl/src/plan/duplicates.rs"
line = 250
claim = "Works out a milestone's first launch; lines 169, 197 and 244 hold the tally and the step names"

[[source]]
path = "tomlctl/src/plan/checkpoint.rs"
line = 371
claim = "Works out the first launch the same way; line 42 holds the cleanup support word"

[[source]]
path = "tomlctl/src/plan/next.rs"
line = 524
claim = "Repeats the gate-command test of lines 296-297; line 548 names the duplicates step"

[[source]]
path = "tomlctl/src/plan/stage.rs"
line = 39
claim = "The home of the step prefixes that are shared"

[[source]]
path = "tomlctl/src/plan/run_duplicates.rs"
line = 99
claim = "Tallies outcomes; line 150 parses a block to a one-line error, line 183 tests a blank key"

[[source]]
path = "tomlctl/src/plan/schema_duplicates.rs"
line = 58
claim = "DuplicateCheck, the type both tallies read"

[[source]]
path = "tomlctl/src/plan/origin.rs"
line = 80
claim = "is_add, what makes a changes entry an add entry"

[[source]]
path = "tomlctl/src/plan/check.rs"
line = 751
claim = "The same add-entry test inline; lines 938 and 959 name the use words"

[[source]]
path = "tomlctl/src/time.rs"
line = 93
claim = "instant, the new shared reader of a stored datetime"

[[source]]
path = "tomlctl/src/review/stats.rs"
line = 1558
claim = "The same conversion written inline"

[[source]]
path = "tomlctl/src/plan/records.rs"
line = 807
claim = "The same conversion written inline"

[[source]]
path = "tomlctl/src/plan/schema.rs"
line = 1033
claim = "insert_records, passed over by the blocks at lines 1665 and 1683"

[[source]]
path = "tomlctl/src/io.rs"
line = 651
claim = "parse_toml_reason, the recorded owner O10 of the one-line TOML parse error"

[[source]]
path = "tomlctl/src/plan/run_note.rs"
line = 376
claim = "require, the blank-key refusal; line 269 is an older block parse"

[[source]]
path = "tomlctl/src/plan/critique.rs"
line = 911
claim = "An older block parse with a one-line error"

[[source]]
path = "tomlctl/src/plan/note_sources.rs"
line = 83
claim = "An older block parse whose error is not folded to one line"

[[source]]
path = "tomlctl/src/tasks/precedent.rs"
line = 33
claim = "The use words as they are read"

[[source]]
path = "tomlctl/src/review/schedule.rs"
line = 1263
claim = "The use words as they are written"

[[source]]
path = "claude/skills/tomlctl/references/plan-engine.md"
line = 77
claim = "An open survey run blocks nothing"

[[source]]
path = "claude/skills/tomlctl/references/plan-next.md"
line = 33
claim = "The same fact again"

[[source]]
path = "claude/skills/tomlctl/references/plan-store.md"
line = 317
claim = "The same fact again; lines 264 and 366 hold the stamp and the did words"

[[source]]
path = "claude/skills/tomlctl/references/plan-run.md"
line = 39
claim = "The did words again"

[[source]]
path = "claude/skills/tomlctl/references/plan-duplicates.md"
line = 71
claim = "The stamp 13 again"

[[source]]
path = "claude/skills/tomlctl/references/owners.md"
line = 120
claim = "The cap of forty owners and the folder rule"

[[source]]
path = "claude/skills/tomlctl/references/plan.md"
line = 365
claim = "The cap of forty owners again"

[[source]]
path = "tomlctl/tests/plan_duplicates.rs"
line = 69
claim = "plan_path and plan_text test helpers"

[[source]]
path = "tomlctl/tests/plan_run_records.rs"
line = 97
claim = "The same plan_text"

[[source]]
path = "tomlctl/tests/plan_request.rs"
line = 62
claim = "The same plan_text"

[[source]]
path = "tomlctl/tests/plan_emit.rs"
line = 2709
claim = "The same plan_path"

[[source]]
path = "tomlctl/tests/common/mod.rs"
line = 644
claim = "flow_dir, beside which the shared helper belongs"
```

## Answer

Fifteen, numbered as in the records below. Paths are under `tomlctl/src/` unless they say otherwise.

- **Rules written twice in shipped code:** 1 the run-note path, 2 a milestone's first launch, 3 the run step names, 4 "has gate commands", 5 the tally by outcome, 6 the add-entry test, 7 reading a stored datetime, 8 the `cleanup` support word, 9 the use words.
- **A helper that was there and not called:** 10 `parent_dir`, 11 `insert_records`, 12 `parse_toml_reason` (owner O10), 13 `require`.
- **Docs and tests only:** 14 three facts in the tomlctl references, 15 the `plan.toml` test helpers.

No pair gives different results today. 1, 2, 4 and 10 are the ones where a later change to one copy would go unnoticed. 8, 9, 13, 14 and 15 are small. O10 is the only `owners list` entry the change writes again.

## Findings

- **Library/API or file**: 1. `tomlctl/src/plan/view/usable.rs:142-144` `built`
- **Source**: `usable.rs:142,144`; `plan/run_notes.rs:111`; `plan/claims.rs:149`
- **Evidence-grade**: high
- **Finding**: Where a task's run note lives is written again; give `FlowPaths` one function for it and call it from both readers.
- **Details**: `format!("notes/run/task-{task}.md")` is in `usable.rs:142` and `run_notes.rs:111`, and `usable.rs:144` adds `docs/flows/<slug>/` by hand although `FlowPaths::run_notes_dir` holds that directory. Home: `plan/claims.rs`, on `FlowPaths`.
- **Counter**: Wrong if `read_note` needs the flow-relative form and no caller can derive it from the repo-relative one.
- **Impact on plan / report**: one fix over `claims.rs`, `run_notes.rs`, `view/usable.rs`.

- **Library/API or file**: 2. `tomlctl/src/plan/duplicates.rs:250-255` `time_to_gate`
- **Source**: `duplicates.rs:250-255`; `plan/checkpoint.rs:370-377` (`respecified`)
- **Evidence-grade**: high
- **Finding**: "When a milestone was first launched" is worked out twice; keep one function and call it from both.
- **Details**: Both take the `implement:<id>` runs that are not `Skipped`, read `started` through `instant` and take the minimum. `respecified` also narrows to runs holding one task, which an optional task id covers. Home: `plan/checkpoint.rs`, beside `stamps_of`, which `duplicates.rs` already imports.
- **Counter**: Wrong if one of the two is meant to treat abandoned launches differently; neither says so.
- **Impact on plan / report**: one fix over `duplicates.rs` and `checkpoint.rs`.

- **Library/API or file**: 3. `tomlctl/src/plan/duplicates.rs:197` and `:244` (`check_time`, `implement_step`)
- **Source**: `rg '"implement:|"duplicates:' tomlctl/src/plan`
- **Evidence-grade**: high
- **Finding**: The step names `duplicates:<id>` and `implement:<id>` are spelled out again; put both prefixes beside `SURVEY_PREFIX` in `plan/stage.rs`.
- **Details**: `duplicates:` is also in `next.rs:548`. `implement:` has older copies in the files below. The change itself put `SURVEY_PREFIX` in `stage.rs:39` and shared it, so that is the home.
- **Counter**: Wrong if the change is to leave the older `implement:` copies alone, in which case only the `duplicates:` pair is worth fixing.
- **Instances**: `duplicates:` in `duplicates.rs:197`, `next.rs:548`. `implement:` in `duplicates.rs:244`, `next.rs:238`, `checkpoint.rs:370`, `emit.rs:1055`, `mod.rs:73`, `progress.rs:26`, `request.rs:52`, `run_notes.rs:28`, `run_report.rs:42`, `lane.rs:42`, `records.rs:793` and `:889`. Complete for non-test code under `plan/`.
- **Impact on plan / report**: small for `duplicates:`; wider if every `implement:` copy moves.

- **Library/API or file**: 4. `tomlctl/src/plan/next.rs:518-525` `duplicates_owed`
- **Source**: `next.rs:203` and `:296-297` in `step`; `next.rs:518-525`
- **Evidence-grade**: high
- **Finding**: `duplicates_owed` gathers the milestone's refs and tests for gate commands again, which `step` has already done; share one helper.
- **Details**: `!(sets.commands.is_empty() && sets.held.is_empty())` is at lines 297 and 525, each after its own `gate_sets` call, so the `gate` rule builds the sets twice. Home: a method on the value `gate_sets` returns, in `plan/gate/list.rs`, called by both.
- **Counter**: The second `gate_sets` call is needed for the `reproduce` caller at `next.rs:107`, which has no sets; only the test itself and the call from `step` are repeats.
- **Impact on plan / report**: one fix over `next.rs` and `gate/list.rs`.

- **Library/API or file**: 5. `tomlctl/src/plan/run_duplicates.rs:99-109` `run`
- **Source**: `run_duplicates.rs:99-109`; `plan/duplicates.rs:169-178` (`counts`) and `:397-403` (`as_json`)
- **Evidence-grade**: high
- **Finding**: Counting a check's duplicates by outcome, and naming the five counts in JSON, is written in both new leaves; keep one tally.
- **Details**: Both define the same `count` closure and the keys `found`, `fixed`, `deferred`, `dropped`, `left`. A fifth outcome would have to be added in both. Home: `plan/schema_duplicates.rs`, with `Counts` made by a method on `DuplicateCheck`.
- **Counter**: Wrong if the two outputs are meant to name different sets of counts; the reference gives them the same five.
- **Impact on plan / report**: one fix over the three files.

- **Library/API or file**: 6. `tomlctl/src/plan/origin.rs:80-82` `is_add`
- **Source**: `origin.rs:81`; `plan/check.rs:751` (`added_after_approval`)
- **Evidence-grade**: high
- **Finding**: What makes a `[[changes]]` entry an add entry is still written in `check.rs`; call `origin::add_entries` there.
- **Details**: Both test `field == "*"` with an empty `old`. The other scans were moved to `origin.rs` by this change; this one was reported as a tangential in the task-2 run note. Home: `plan/origin.rs`.
- **Counter**: Wrong if `check.rs` may not depend on `origin.rs`; both are modules of `plan` and nothing forbids it.
- **Impact on plan / report**: one line in `check.rs`.

- **Library/API or file**: 7. `tomlctl/src/time.rs:93-95` `instant`
- **Source**: `time.rs:94`; `review/stats.rs:1558`; `plan/records.rs:807`
- **Evidence-grade**: high
- **Finding**: Two inline copies of the datetime-to-timestamp conversion remain beside the new shared function; call it.
- **Details**: The change replaced the private `instant` functions with `time::instant`. `first_approval` in `stats.rs` still does `a.at.to_string().parse().ok()`, and `records.rs` does the same with its own error, which `ok_or_else(not_a_stamp)` keeps. Home: `time.rs`.
- **Counter**: Both sites are older code in files this change does not touch, so the caller may prefer the backlog.
- **Instances**: `review/stats.rs:first_approval`, `plan/records.rs:807`; searched `to_string\(\)\.parse\(\)` and `parse::<(jiff::)?Timestamp>`; the other hits parse stored text, not a TOML datetime.
- **Impact on plan / report**: two one-line edits outside the changed files.

- **Library/API or file**: 8. `tomlctl/src/plan/duplicates.rs:43` `CLEANUP`
- **Source**: `duplicates.rs:43`; `plan/checkpoint.rs:42` (`PASS_SUPPORT`)
- **Evidence-grade**: medium
- **Finding**: The `support` word of a cleanup milestone is spelled in two constants; build `PASS_SUPPORT` from one shared `CLEANUP`.
- **Details**: `PASS_SUPPORT` is `["settle", "apply", "cleanup"]` and both sites compare it with `spec.support.trim()`. Home: `plan/checkpoint.rs`.
- **Counter**: Wrong if one word is expected to change without the other; both name the same milestone.
- **Impact on plan / report**: small.

- **Library/API or file**: 9. `tomlctl/src/review/schedule.rs:1263` `precedent`
- **Source**: `schedule.rs:1263`; `tasks/precedent.rs:33-35`; `plan/check.rs:938` and `:959`
- **Evidence-grade**: medium
- **Finding**: The use words are read in one module and written as literals in another; give `Use` its word and write entries through it.
- **Details**: `parse` matches `call`, `extend` and `follow`, while `schedule.rs` formats `extend` and `call` itself, so a renamed word would still be minted. The two messages in `check.rs` name the words as advice. Home: `tasks/precedent.rs`.
- **Counter**: `precedent.rs` calls itself the one parser, not the one writer, and the words are fixed by the documented format.
- **Impact on plan / report**: small.

- **Library/API or file**: 10. `tomlctl/src/review/bounds.rs:250-254` `folder_of`
- **Source**: `bounds.rs:252-253`; `review/cells/mod.rs:166-168`; `review/survey.rs:576-579`
- **Evidence-grade**: high
- **Finding**: "The folder holding a file, `.` at the root" is a third copy of `parent_dir`; have `folder_of` call the one in `cells/mod.rs`.
- **Details**: `folder_of` adds only `canonical_path(instance_path(site))` before the same `rsplit_once('/')` rule. `bounds.rs` already imports from `super::cells`, so `parent_dir` needs only `pub(super)`. The `survey.rs` copy is older and can go the same way.
- **Counter**: `canonical_path` keeps a leading `/`, so an absolute path at the root would give an empty folder in all three copies alike.
- **Impact on plan / report**: one fix over `bounds.rs` and `cells/mod.rs`, with `survey.rs` optional.

- **Library/API or file**: 11. `tomlctl/src/plan/schema.rs:1665-1701` `attempt_to_toml`
- **Source**: `schema.rs:1033-1045` (`insert_records`); `schema.rs:1665-1701`
- **Evidence-grade**: high
- **Finding**: The `provides` and `reuse` blocks write out "insert the array only when it is not empty", which `insert_records` in the same file does; call it.
- **Details**: `insert_records(&mut table, "provides", provides, ...)` does the same with the row closure kept. The older `sources` block just above has the same shape. Home: `insert_records`.
- **Counter**: Wrong if `insert_records` is meant for root arrays only; its signature takes any `Table`.
- **Impact on plan / report**: one edit in `schema.rs`.

- **Library/API or file**: 12. `tomlctl/src/plan/run_duplicates.rs:150-155` `read_block`
- **Source**: `tomlctl owners list --touching tomlctl/src/io.rs` (O10, "one-line TOML parse error"); `io.rs:651`; `run_duplicates.rs:150-155`
- **Evidence-grade**: high
- **Finding**: The new block reader parses TOML to a one-line error by hand; `io::parse_toml_reason` does that and returns the same `Table`.
- **Details**: Older block readers do it by hand too, and `note_sources.rs` does not fold its message to one line. `parse_toml_reason` also gives a line number, counted from the start of the block. Home: `io.rs`.
- **Counter**: The message would change to hold `TOML parse error at line N`, and N is a line of the block, not of the note.
- **Instances**: `run_duplicates.rs:150`, and older `run_note.rs:269`, `critique.rs:911`, `note_sources.rs:83`. Complete; searched `not valid TOML`.
- **Impact on plan / report**: one edit, or four if the older readers move too.

- **Library/API or file**: 13. `tomlctl/src/plan/run_duplicates.rs:183-185` `noted`
- **Source**: `run_duplicates.rs:183-185`; `plan/run_note.rs:376-381` (`require`)
- **Evidence-grade**: high
- **Finding**: The refusal of a blank required key is written again; make `require` `pub(super)` and call it.
- **Details**: Both are new in this change and give the same text, ``it has no `<key>` ``. `noted` already calls `run_note::strings` and `run_note::string_list`. Home: `run_note.rs`.
- **Counter**: It is one key at one site, so the gain is three lines.
- **Impact on plan / report**: small; goes with 12.

- **Library/API or file**: 14. `claude/skills/tomlctl/references/plan-store.md:317`, `:366` and `:264`
- **Source**: `plan-engine.md:77`, `plan-next.md:33`, `plan-run.md:39-40`, `plan-duplicates.md:70-71`, `owners.md:119-122`, `plan.md:365`, all in that folder
- **Evidence-grade**: high
- **Finding**: Four facts the change adds are stated in more than one reference; state each in its home and link to it.
- **Details**: That an open `survey:<folder>` run blocks nothing is in `plan-engine.md:77`, `plan-next.md:33` and `plan-store.md:317`; home `plan-engine.md`. The five `did` words are in `plan-run.md:39-40` and `plan-store.md:366`; home `plan-store.md`. The stamp `13` is in `plan-duplicates.md:71` and `plan-store.md:264`; home `plan-store.md`. The cap of forty owners is in `owners.md:120` and `plan.md:365`; home `plan.md`, with the folder rule left in `owners.md`.
- **Counter**: `plan-next.md` must say why such a run is absent from `settle`, so a short mention there may be wanted.
- **Impact on plan / report**: prose only.

- **Library/API or file**: 15. `tomlctl/tests/plan_duplicates.rs:69-75` `plan_path`, `plan_text`
- **Source**: `rg '^fn plan_(text|path)' tomlctl/tests`; `tests/common/mod.rs:644`
- **Evidence-grade**: high
- **Finding**: The helpers that find and read a flow's `plan.toml` are copied into another test file; move them beside `common::flow_dir`.
- **Details**: `plan_text` is also in `plan_run_records.rs:97` and `plan_request.rs:62`, and `plan_path` in `plan_emit.rs:2709`. `common` already has `flow_tasks_path` and `flow_review_store_path` for the other two stores. Home: `tests/common/mod.rs`.
- **Counter**: Tests only, and each copy is one to five lines.
- **Impact on plan / report**: tests only.

Coverage: read the whole `git diff HEAD` of the listed files and every untracked file among them; `plan/milestone.rs` and `plan/store.rs` have no uncommitted change. Ran `owners list` with one `--touching` per changed file, and `rg` over `tomlctl/src` and `tomlctl/tests` for each rule above; built and ran no test, so "behaves the same" is from reading. Ruled out: `time::instant`, `convert::base64`, `find_block`, `milestone_index` and the `origin.rs` readers, which this change made the one home; `later_findings`, which calls the shared `owns`; `duplicates.rs` `span` beside `review/stats.rs` `run_minutes`, which read different run types; `concern_owners.rs` `top_folder` beside `cells/slicing.rs` `subsystem`, which answer different questions; the "expected one of" refusals, whose wording differs by site across the crate; the feature lists in `README.md` and `capabilities.md`, an existing convention; the two readings of the review store in `duplicates.rs` and `checkpoint.rs`, which call the same loaders.
