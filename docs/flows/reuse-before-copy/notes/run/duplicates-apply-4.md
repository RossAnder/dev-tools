Verdict: Fourteen duplicates touch this change; three already differ, the first being the reader of `( )` groups at `tomlctl/src/agents/audit.rs:1664`, which ignores quotes while the new one at `tomlctl/src/agents/audit.rs:923` does not.

```toml sources
read_at = "398e6b5a9ff158dfb273361ab471b1a416980051"
dirty = [".claude/owners.toml", "claude/skills/commit-conventions/SKILL.md", "claude/skills/implement-engine/references/finish-reentry.md", "claude/skills/implement-engine/references/gate.md", "claude/skills/review-engine/references/agent-waves.md", "tomlctl/src/agents/audit.rs", "tomlctl/src/backlog/triage.rs", "tomlctl/src/cli/types/plan.rs", "tomlctl/src/flow/tracking.rs", "tomlctl/src/io.rs", "tomlctl/src/items/mod.rs", "tomlctl/src/json.rs", "tomlctl/src/ledgers.rs", "tomlctl/src/migrate_support.rs", "tomlctl/src/plan/approve.rs", "tomlctl/src/plan/commit_paths.rs", "tomlctl/src/plan/duplicates.rs", "tomlctl/src/plan/page.rs", "tomlctl/src/plan/records.rs", "tomlctl/src/plan/schema.rs", "tomlctl/tests/backlog_write.rs", "xtask/src/migrate/mod.rs"]

[[source]]
path = "tomlctl/src/agents/audit.rs"
line = 923
claim = "simple_commands now records each unquoted ( and ) from the lexer's tokens"

[[source]]
path = "tomlctl/src/agents/audit.rs"
line = 1664
claim = "group_marks finds ( ) and { } marks by splitting the raw line at whitespace, quotes ignored"

[[source]]
path = "tomlctl/src/agents/audit.rs"
line = 645
claim = "command_at, new, walks past wrappers, options, option values, assignments and durations over lexed words"

[[source]]
path = "tomlctl/src/agents/audit.rs"
line = 1396
claim = "without_wrappers walks past four wrappers and assignments over raw text"

[[source]]
path = "tomlctl/src/json.rs"
line = 269
claim = "read_consistently, new, takes the shared lock when the sidecar is checked"

[[source]]
path = "tomlctl/src/io.rs"
line = 831
claim = "read_doc_owned makes the same choice for a TOML store, as read_doc does at line 814"

[[source]]
path = "tomlctl/src/cli/dispatch.rs"
line = 437
claim = "owners list makes the same choice inline, as inputs list does at line 330"

[[source]]
path = "tomlctl/src/ledgers.rs"
line = 203
claim = "the rewritten write_guarded builds the stale entry for a row that is gone"

[[source]]
path = "tomlctl/src/backlog/triage.rs"
line = 429
claim = "triage builds the same entry"

[[source]]
path = "tomlctl/src/backlog/focus.rs"
line = 230
claim = "focus builds the same entry"

[[source]]
path = "tomlctl/src/items/mod.rs"
line = 137
claim = "is_empty_json, which decides what a RowEdit skips"

[[source]]
path = "tomlctl/src/ledgers.rs"
line = 171
claim = "is_empty, the same test"

[[source]]
path = "tomlctl/src/backlog/schema.rs"
line = 606
claim = "is_empty_json, the same test"

[[source]]
path = "xtask/src/migrate/mod.rs"
line = 88
claim = "the new SETTINGS constant"

[[source]]
path = "tomlctl/src/migrate_support.rs"
line = 259
claim = "the path the migration really reads and writes, spelled again"

[[source]]
path = "tomlctl/src/flow/tracking.rs"
line = 437
claim = "the same path, joined by hand"

[[source]]
path = "tomlctl/src/plan/holders.rs"
line = 83
claim = "the same path, as a literal"

[[source]]
path = "tomlctl/src/plan/records.rs"
line = 32
claim = "FINISH_OUTCOMES spells four words of the RunOutcome vocabulary"

[[source]]
path = "tomlctl/src/plan/schema.rs"
line = 201
claim = "RunOutcome owns those words"

[[source]]
path = "tomlctl/src/cli/types/plan.rs"
line = 1225
claim = "the help of --kind types out the words PAGE_KINDS holds; lines 516, 1379 and 1514 do the same for three more flags"

[[source]]
path = "tomlctl/src/plan/view.rs"
line = 111
claim = "a refusal of a flag value outside its vocabulary"

[[source]]
path = "claude/skills/commit-conventions/SKILL.md"
line = 146
claim = "a body wraps at the project's body_wrap_at, 72 by default"

[[source]]
path = "claude/skills/commit-conventions/SKILL.md"
line = 103
claim = "a body wraps at 72, with no setting named; the checklist at line 133 says the same"

[[source]]
path = "claude/skills/implement-engine/references/gate.md"
line = 134
claim = "whether a row added after the run makes it owe a held run or the full list"

[[source]]
path = "claude/skills/implement-engine/references/finish-reentry.md"
line = 93
claim = "the same decision, written out again beside a link to gate.md"

[[source]]
path = "claude/skills/review-engine/SKILL.md"
line = 168
claim = "the fallback conditions, with an index showing no cell launched"

[[source]]
path = "claude/skills/review-engine/references/agent-waves.md"
line = 14
claim = "the same conditions, now with the exact ending of the errors"

[[source]]
path = ".claude/owners.toml"
line = 1969
claim = "O94, moved by this change to convert.rs"

[[source]]
path = ".claude/owners.toml"
line = 2243
claim = "O112, nearly the same concern with the same owner"

[[source]]
path = "tomlctl/src/convert.rs"
line = 53
claim = "str_field, the one helper both entries mean"

[[source]]
path = "tomlctl/tests/backlog_write.rs"
line = 1660
claim = "assert_triage_conflict, new"

[[source]]
path = "tomlctl/tests/backlog_write.rs"
line = 912
claim = "an older test in the same file writes the same steps out"
```

```toml duplicates
[[duplicate]]
what = "Finding the ( and ) that open and close a group in a shell text"
copies = ["tomlctl/src/agents/audit.rs:923", "tomlctl/src/agents/audit.rs:1664"]
home = "tomlctl/src/agents/audit.rs"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "Walking past the wrappers before a command, their options, the values of those, and assignments"
copies = ["tomlctl/src/agents/audit.rs:645", "tomlctl/src/agents/audit.rs:1396", "tomlctl/src/agents/audit.rs:1446"]
home = "tomlctl/src/agents/audit.rs"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "The column a commit message's body wraps at"
copies = ["claude/skills/commit-conventions/SKILL.md:103", "claude/skills/commit-conventions/SKILL.md:133", "claude/skills/commit-conventions/SKILL.md:146"]
home = "claude/skills/commit-conventions/SKILL.md"
class = "differs"
shipped = false
older = true

[[duplicate]]
what = "Taking the shared lock around the sidecar check and the read, only when the sidecar is checked"
copies = ["tomlctl/src/json.rs:269", "tomlctl/src/io.rs:814", "tomlctl/src/io.rs:831", "tomlctl/src/cli/dispatch.rs:330", "tomlctl/src/cli/dispatch.rs:437"]
home = "tomlctl/src/io.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "The stale entry for a row that is gone: field id, expected the id, found null"
copies = ["tomlctl/src/ledgers.rs:203", "tomlctl/src/backlog/triage.rs:429", "tomlctl/src/backlog/focus.rs:230"]
home = "tomlctl/src/items/mod.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "The test for an empty JSON value: null, empty text or an empty array"
copies = ["tomlctl/src/items/mod.rs:137", "tomlctl/src/ledgers.rs:171", "tomlctl/src/backlog/schema.rs:606"]
home = "tomlctl/src/convert.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "The path of the project's .claude/settings.json"
copies = ["xtask/src/migrate/mod.rs:88", "tomlctl/src/migrate_support.rs:259", "tomlctl/src/flow/tracking.rs:437", "tomlctl/src/plan/holders.rs:83"]
home = "tomlctl/src/layout.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "The words ok, errors, stopped and failed of a run's outcome"
copies = ["tomlctl/src/plan/records.rs:32", "tomlctl/src/plan/schema.rs:201"]
home = "tomlctl/src/plan/schema.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "The values four plan flags take, in the new shared constants and typed again in the flags' help"
copies = ["tomlctl/src/plan/records.rs:32", "tomlctl/src/cli/types/plan.rs:516", "tomlctl/src/plan/page.rs:43", "tomlctl/src/cli/types/plan.rs:1225", "tomlctl/src/plan/duplicates.rs:42", "tomlctl/src/cli/types/plan.rs:1379", "tomlctl/src/plan/commit_paths.rs:37", "tomlctl/src/cli/types/plan.rs:1514"]
home = "tomlctl/src/cli/types/plan.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "The refusal of a plan flag's value that is outside its vocabulary, in three wordings"
copies = ["tomlctl/src/plan/view.rs:111", "tomlctl/src/plan/duplicates.rs:78", "tomlctl/src/plan/approve.rs:380", "tomlctl/src/plan/records.rs:846", "tomlctl/src/plan/commit_paths.rs:52", "tomlctl/src/plan/page.rs:67"]
home = ""
class = "other"
shipped = true
older = true

[[duplicate]]
what = "Whether an accepted gate run still counts once a row was added after it, or the full list runs again"
copies = ["claude/skills/implement-engine/references/gate.md:134", "claude/skills/implement-engine/references/finish-reentry.md:93"]
home = "claude/skills/implement-engine/references/gate.md"
class = "other"
shipped = false
older = true

[[duplicate]]
what = "When a review wave falls back from the Workflow to Agent waves"
copies = ["claude/skills/review-engine/references/agent-waves.md:14", "claude/skills/review-engine/SKILL.md:168"]
home = "claude/skills/review-engine/references/agent-waves.md"
class = "other"
shipped = false
older = true

[[duplicate]]
what = "Two owner entries for reading a row's string field, both naming convert.rs since this change"
copies = [".claude/owners.toml:1969", ".claude/owners.toml:2243"]
home = ".claude/owners.toml"
class = "other"
shipped = false
older = true

[[duplicate]]
what = "Test steps: a backlog triage call refused by the parser as a conflict, with the store unchanged"
copies = ["tomlctl/tests/backlog_write.rs:1660", "tomlctl/tests/backlog_write.rs:912"]
home = "tomlctl/tests/backlog_write.rs"
class = "other"
shipped = false
older = true
```

## Answer

- **Differ today**: the two `( )` readers (the lexer's is better), the two wrapper walks (`command_at` is better at finding the command), and the wrap column (`SKILL.md:146`, which honours the setting, is better).
- **Written twice in shipped code**: the lock choice (`read_consistently` is the best shape, but belongs in io.rs); the stale entry and the empty test (copies equal); the settings path (the new constant is better, but out of tomlctl's reach); the outcome words (the enum is better); the flag help (the constants are better).
- **Smaller**: the refusal wording, two doc rules, a doubled owner entry and one test. They agree in meaning today.
- **Overlap with open findings**: the lock is F487, the stale entry F306, the empty test F307. The settings path lies beside F358, which covers the reader and not the path.
- **The other reported places**: this change writes no side of them, so they are not in the block. Most still show their copies. F290's agent list now has one definition, `tomlctl/src/tasks/schema.rs:78`.

## Findings

- **Library/API or file**: `tomlctl/src/agents/audit.rs:1664` `group_marks`; `:923` in `simple_commands`
- **Source**: both functions and their callers, read whole
- **Evidence-grade**: high for the difference, medium for its effect, which was read and not run
- **Finding**: Take the group marks of `without_heredoc_bodies` from the lexer.
- **Details**: `group_marks` splits the raw line at whitespace, so the `(y` in `bash a.sh "x (y"` opens a group. A later word starting `)` then joins that line to its own command, `names_shell` sees `bash`, and a heredoc body that is file content is kept and judged. The lexer sees no bracket inside quotes.
- **Counter**: `group_marks` also reports `{` and `}`, leaves out `$(` and `((`, and works a line at a time; the lexer's list does none of these yet. The cost today is a false lead, not a missed command.
- **Impact on plan / report**: small but not trivial.

- **Library/API or file**: `tomlctl/src/agents/audit.rs:645` `command_at`; `:1396` `without_wrappers` with `:1446` `skip_options`
- **Source**: the three functions, read whole; callers at `audit.rs:1085`, `:1362` and `tomlctl/src/plan/run_report.rs:532`
- **Evidence-grade**: high for the difference
- **Finding**: Keep one walk that gives the place of the command, and have `without_wrappers` cut the text there.
- **Details**: The change made both read their valued options from `LEADS`, but each still has its own loop, and `without_wrappers` names its four wrappers again at line 1417. So `nohup`, `sudo`, `command` and `exec` are passed by `command_at` and stop `without_wrappers`. A worker's `nohup tomlctl plan task-check …` is therefore not recognised as its own run.
- **Counter**: The short list may be meant: `without_wrappers` grants exemptions, and its doc comment names the four. It also keeps a leading `cd <dir> &&` and returns text, which `command_at` does not.
- **Impact on plan / report**: if the short list is meant, share the walk with the list as a parameter and say why at the site.

- **Library/API or file**: `claude/skills/commit-conventions/SKILL.md:103`, `:133`, `:146`
- **Source**: the three lines; `body_wrap_at` in `claude/skills/commit-conventions/templates/commit-conventions.toml.example:14`
- **Evidence-grade**: high
- **Finding**: Say "wrap at `body_wrap_at` (default 72)" once and have the other two lines point at it.
- **Details**: The new text honours the project's setting. The drafting rule and the checklist still say 72, so a project set to 100 gets two answers in one file.
- **Counter**: A reader could take 72 as shorthand for the default; neither line says so.
- **Impact on plan / report**: trivial.

- **Library/API or file**: `tomlctl/src/json.rs:269` `read_consistently`; `tomlctl/src/io.rs:814`, `:831`; `tomlctl/src/cli/dispatch.rs:330`, `:437`
- **Source**: all five sites
- **Evidence-grade**: high
- **Finding**: Move `read_consistently` to io.rs as `pub(crate)` and call it from the other four.
- **Details**: It takes any closure, so it fits the TOML reads and the two list verbs, which pass `verify && path.exists()`. The comment on why the lock is needed, at `io.rs:805`, should move with it.
- **Counter**: F487 proposes a helper that also runs `maybe_verify_integrity`; the dry runs check through `verify_before_write` instead, so that form would not fit them.
- **Instances**: `flow/resolve.rs`, `flow/list.rs` and `flow/doctor.rs` also take the lock around a check, with other rules on failure; not compared, so incomplete (≥5)
- **Impact on plan / report**: closes most of F487.

- **Library/API or file**: `tomlctl/src/ledgers.rs:203` `write_guarded`; `tomlctl/src/backlog/triage.rs:429` `filter_on`; `tomlctl/src/backlog/focus.rs:230`
- **Source**: the three literals
- **Evidence-grade**: high
- **Finding**: Add `StaleOp::gone(id)` beside the struct at `tomlctl/src/items/mod.rs:171` and call it from each.
- **Details**: This change rewrote the ledgers copy as a literal again. All three give the same entry.
- **Counter**: None of the three differs, so only a later change to the entry would show the cost.
- **Impact on plan / report**: trivial; it is F306.

- **Library/API or file**: `tomlctl/src/items/mod.rs:137`, `tomlctl/src/ledgers.rs:171`, `tomlctl/src/backlog/schema.rs:606`
- **Source**: the three bodies, equal arm for arm
- **Evidence-grade**: high
- **Finding**: Move `is_empty_json` to convert.rs as `pub(crate)` and delete the other two.
- **Details**: The change edited only the doc comment of the items copy. It counts because `RowEdit`, now shared by ledgers.rs and items/mod.rs, relies on that rule in both.
- **Counter**: The code of all three predates this change.
- **Impact on plan / report**: trivial; it is F307.

- **Library/API or file**: `xtask/src/migrate/mod.rs:88` `SETTINGS`; `tomlctl/src/migrate_support.rs:259`; `tomlctl/src/flow/tracking.rs:437`; `tomlctl/src/plan/holders.rs:83`
- **Source**: the four sites
- **Evidence-grade**: high
- **Finding**: Put a `pub const` for the path in layout.rs, beside `REGISTRY_STORE`, and use it at each.
- **Details**: xtask backs up and reports `SETTINGS`, while `migrate_support` edits a path it spells itself. If the two parted, the file edited would not be the file backed up. The change already made `INPUTS_STORE` and `REGISTRY_STORE` public for the same reason.
- **Counter**: The path is Claude Code's and will hardly change; `holders.rs` lists it with `settings.local.json`.
- **Impact on plan / report**: trivial.

- **Library/API or file**: `tomlctl/src/plan/records.rs:32` `FINISH_OUTCOMES`; `tomlctl/src/plan/schema.rs:201` `RunOutcome`
- **Source**: the constant, the enum and the diff of `finish_outcome`
- **Evidence-grade**: high
- **Finding**: Build the constant from the variants, `RunOutcome::Ok.as_str()` and so on, with `as_str` made a `const fn` in the `vocabulary!` macro.
- **Details**: The older code listed variants, so a renamed word followed by itself. The new list is text, so a renamed word would be refused by `plan run finish` with no compile error. The older form is better on this point; the new one is better at being shared with `capabilities`.
- **Counter**: A test of `plan run finish` with the renamed word would catch it.
- **Impact on plan / report**: trivial.

- **Library/API or file**: `tomlctl/src/cli/types/plan.rs:516`, `:1225`, `:1379`, `:1514`
- **Source**: those help texts against `FINISH_OUTCOMES`, `PAGE_KINDS`, `DUPLICATES_ROLES` and `COMMIT_KINDS`
- **Evidence-grade**: high
- **Finding**: Build each help text from its constant.
- **Details**: The change gave each vocabulary one constant for the validator and `capabilities`, and left the help typed. The constants are the better copy.
- **Counter**: The lists agree today. Two of the help texts say more than the list, which a format string can keep.
- **Instances**: `plan.rs:1250` does the same for the older `VIEW_ROLES`, and `:758` types the duplicate outcomes, a line this change edited; incomplete (≥6)
- **Impact on plan / report**: same fix shape as F479, which does not name these flags.

- **Library/API or file**: `tomlctl/src/plan/view.rs:111`, `duplicates.rs:78`, `approve.rs:380`, `records.rs:846`, `commit_paths.rs:52`, `page.rs:67`
- **Source**: the six messages
- **Evidence-grade**: high
- **Finding**: One function taking the flag, the value and the vocabulary could word them all.
- **Details**: Four say "unknown `--x` value `v`: expected one of"; the other two say "is not one of" and "is no page". The first wording is the better, being the commonest and the clearest.
- **Counter**: Each is one `format!`, and page.rs matches on its value, so a shared check saves little.
- **Impact on plan / report**: optional.

- **Library/API or file**: `claude/skills/implement-engine/references/gate.md:134`; `finish-reentry.md:93`
- **Source**: both paragraphs
- **Evidence-grade**: high
- **Finding**: Let finish-reentry.md send the reader to "An owing run at re-entry" and drop its own account of the three cases.
- **Details**: gate.md is the better copy, since it holds the two reads that decide. finish-reentry.md repeats what follows from them. The change already cut the third copy, in reentry.md, down to a pointer.
- **Counter**: They agree today, and finish-reentry.md has to say where each result leads next.
- **Impact on plan / report**: optional.

- **Library/API or file**: `claude/skills/review-engine/SKILL.md:168`; `references/agent-waves.md:14`
- **Source**: both lists
- **Evidence-grade**: high
- **Finding**: Keep the list in agent-waves.md and have the skill point at it, or give the skill the exact words too.
- **Details**: The change replaced a loose description with the text a reader can match, `no agent launched`, in one of the two. The skill still says "an index showing no cell launched".
- **Counter**: An orchestrator reads the skill first and may need the conditions there to know it should open the reference.
- **Impact on plan / report**: one line.

- **Library/API or file**: `.claude/owners.toml:1969` O94; `:2243` O112
- **Source**: both entries and `tomlctl/src/convert.rs:53`
- **Evidence-grade**: high
- **Finding**: Keep O112, the more exact wording, with the paths of both, and remove O94 through the `owners` verbs.
- **Details**: The change moved O94 from io.rs to convert.rs, so one helper now has two entries and a worker is shown both.
- **Counter**: O94 could be meant for `item_str` at `convert.rs:58`, which only wraps `str_field`.
- **Instances**: O115 and O157 are such a pair for `without_wrappers`, and O168 and O179 for plan-executor.md; this change touches neither; incomplete (≥3)
- **Impact on plan / report**: no code change.

- **Library/API or file**: `tomlctl/tests/backlog_write.rs:1660` `assert_triage_conflict`; `:912`
- **Source**: both
- **Evidence-grade**: high
- **Finding**: Call the new helper from the older loop over `--reason`, `--resolution` and `--rationale`.
- **Details**: The loop runs `backlog triage`, expects exit 2 and "cannot be used with", and compares the snapshot, which is what the helper does. The change moved one other test to it.
- **Counter**: The older message names the flag pair; the helper prints all the arguments, which include it.
- **Instances**: other test files check the same words after other verbs, with different setups; left out
- **Impact on plan / report**: optional.

Coverage: read the diff of every named source, test and document file; none of them is untracked. Two parts were read through the added lines only: `tomlctl/src/items/mod.rs` and the later hunks of the skill pages. No file was read in full; the functions cited were. Checks: `tomlctl owners list` with one `--touching` per changed file, the open findings behind the reported places through `tomlctl review show`, and searches for each new constant, helper and message across `tomlctl`, `xtask`, `glimpse` and `claude`. No build or test was run. Ruled out: `within` in the runner and in `capture/grid.rs` (different range types); `top_folder` and `subsystem` in `review/cells/slicing.rs` (one split, different fallbacks); `check_registry` (calls existing checks); `owner_entry` (no other packer of text into lines found in the areas read); the fan-out excludes repeated through elaborate.md (a rule and the commands that apply it); the batch kinds in review-verifier.md (they agree with agent-waves.md, and an agent body has to stand alone); the reported places above. For those, a search confirmed that the copies' definitions are still there for most, and each finding was not judged afresh.
