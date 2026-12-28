Verdict: nine duplicates touch this change, six of them already differing, the clearest being which design file may be read (`tomlctl/src/plan/authored.rs:67` against `tomlctl/src/plan/check.rs:331`); of the twelve open findings named as places, F204 is fixed and eleven stand, F173 alone on a line this change rewrote

```toml sources
read_at = "9c8fe52149dccd5b75f0ae78016eb30717987b62"
dirty = [
  "claude/skills/tomlctl/references/gates-config.md",
  "claude/skills/tomlctl/references/plan-engine.md",
  "claude/workflows/implement-milestone.js",
  "claude/workflows/review-pipeline.js",
  "glimpse/src/source/scan.rs",
  "tomlctl/src/backlog/check.rs",
  "tomlctl/src/backlog/edit.rs",
  "tomlctl/src/backlog/evidence.rs",
  "tomlctl/src/backlog/query.rs",
  "tomlctl/src/backlog/triage.rs",
  "tomlctl/src/io.rs",
  "tomlctl/src/plan/authored.rs",
  "tomlctl/src/plan/gate/record.rs",
  "tomlctl/src/plan/target.rs",
  "tomlctl/src/review/query.rs",
]

[[source]]
path = "tomlctl/src/plan/authored.rs"
line = 67
claim = "classify and resolve decide which design paths are listed and read; md_names and design_files each walk for .md files"

[[source]]
path = "tomlctl/src/plan/check.rs"
line = 331
claim = "design_path decides which design file a citation or the plan digest may read"

[[source]]
path = "tomlctl/src/plan/target.rs"
line = 175
claim = "a third lexical rule for a plain design path"

[[source]]
path = "tomlctl/src/review/query.rs"
line = 251
claim = "the new role list of a refusal, beside the older one at line 405"

[[source]]
path = "claude/workflows/review-pipeline.js"
line = 205
claim = "the checker's reproduce prompt, which the change edited, beside the verifier's at line 171"

[[source]]
path = "claude/agents/review-checker.md"
line = 65
claim = "the checker's own statement of the reproduce row, its file and its command"

[[source]]
path = "claude/agents/review-verifier.md"
line = 60
claim = "the verifier's own statement of the same"

[[source]]
path = "claude/skills/tomlctl/references/gates-config.md"
line = 172
claim = "when the gates config is read at HEAD, as this page says it"

[[source]]
path = "claude/skills/tomlctl/references/plan-engine.md"
line = 211
claim = "the same condition, naming a granted request"

[[source]]
path = "tomlctl/src/plan/gate/list.rs"
line = 147
claim = "milestone_config reads HEAD for a row's files or a granted path or write"

[[source]]
path = "glimpse/CLAUDE.md"
line = 29
claim = "says the authored feed stats only the .md files directly in design"

[[source]]
path = "glimpse/src/source/scan.rs"
line = 77
claim = "markdown_stats now stats what authored_paths names"

[[source]]
path = "claude/workflows/implement-milestone.js"
line = 256
claim = "repoRelative, the script's rule for a repo-relative path"

[[source]]
path = "tomlctl/src/plan/claims.rs"
line = 19
claim = "escapes, the Rust rule for the same"

[[source]]
path = "claude/skills/plan-engine/references/approve.md"
line = 42
claim = "defines review_delta and adds the exception for applied edits"

[[source]]
path = "tomlctl/src/backlog/evidence.rs"
line = 74
claim = "the one-path-component rule, also in plan/open.rs"

[[source]]
path = "tomlctl/src/plan/open.rs"
line = 175
claim = "the second copy of the one-path-component rule"

[[source]]
path = "tomlctl/src/backlog/check.rs"
line = 179
claim = "nested, which backlog/query.rs touches repeats inline"

[[source]]
path = "tomlctl/src/backlog/query.rs"
line = 220
claim = "touches, holding the inline copy of nested"

[[source]]
path = "tomlctl/src/backlog/triage.rs"
line = 706
claim = "batch id rules"

[[source]]
path = "tomlctl/src/backlog/edit.rs"
line = 307
claim = "the same batch id rules"

[[source]]
path = "tomlctl/src/backlog/seen.rs"
line = 181
claim = "the required-id rule again"

[[source]]
path = "tomlctl/src/plan/view.rs"
line = 67
claim = "authored text with CRLF folded, in a file the change does not touch"

[[source]]
path = "tomlctl/src/io.rs"
line = 1401
claim = "one of the sites resolving the real path of .claude"

[[source]]
path = "tomlctl/src/plan/gate/record.rs"
line = 1651
claim = "tail, whose line loop repeats gate/run_dir.rs"

[[source]]
path = "tomlctl/src/gate/run_dir.rs"
line = 712
claim = "the shared tail"

[[source]]
path = "tomlctl/src/review/add.rs"
line = 670
claim = "read_normalised, which excerpt in review/query.rs repeats"
```

```toml duplicates
[[duplicate]]
what = "which path under design/ is a design file that may be read, and where it must resolve"
copies = ["tomlctl/src/plan/authored.rs:67", "tomlctl/src/plan/check.rs:331", "tomlctl/src/plan/target.rs:175"]
home = "tomlctl/src/plan/authored.rs"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "naming the roles to pass to --for in a review show refusal"
copies = ["tomlctl/src/review/query.rs:251", "tomlctl/src/review/query.rs:405"]
home = "tomlctl/src/review/query.rs"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "a reproduce row's keys, payload file, citation and record command, in the prompt and again in the agent's own Reproduce check"
copies = ["claude/workflows/review-pipeline.js:205", "claude/workflows/review-pipeline.js:171", "claude/agents/review-checker.md:65", "claude/agents/review-verifier.md:60"]
home = "claude/workflows/review-pipeline.js"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "the shared header, record sentence and closing ban of the two reproduce prompts"
copies = ["claude/workflows/review-pipeline.js:171", "claude/workflows/review-pipeline.js:205"]
home = "claude/workflows/review-pipeline.js"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "when a milestone's gate reads .claude/gates.toml at HEAD"
copies = ["claude/skills/tomlctl/references/gates-config.md:172", "claude/skills/tomlctl/references/plan-engine.md:211"]
home = "claude/skills/tomlctl/references/gates-config.md"
class = "differs"
shipped = false
older = true

[[duplicate]]
what = "which files of docs/flows/<slug>/ the authored feed watches"
copies = ["tomlctl/src/plan/authored.rs:231", "glimpse/CLAUDE.md:29"]
home = "tomlctl/src/plan/authored.rs"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "listing the .md files of an authored folder"
copies = ["tomlctl/src/plan/authored.rs:143", "tomlctl/src/plan/authored.rs:165"]
home = "tomlctl/src/plan/authored.rs"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "whether a path is repo-relative and cannot climb out of the repository"
copies = ["claude/workflows/implement-milestone.js:256", "tomlctl/src/plan/claims.rs:19"]
home = ""
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "what review_delta lists"
copies = ["claude/skills/tomlctl/references/plan-engine.md:39", "claude/skills/plan-engine/references/approve.md:42"]
home = "claude/skills/tomlctl/references/plan-engine.md"
class = "other"
shipped = false
older = true
```

## Answer

Nine, in the order of the block. All were read from code; none was run.

1. **Design file rule**: three versions, and the listing and the plan digest can disagree on one file.
2. **Roles in a refusal**: the new code repeats the older list in the same file and joins it differently.
3. **Reproduce row, prompt against agent body**: they ask for different citations.
4. **The two reproduce prompts** (F173): the edited line still repeats the verifier prompt's record sentence.
5. **Gates config at `HEAD`**: the edited page leaves out that a request must be granted.
6. **Watched files**: `glimpse/CLAUDE.md` is now wrong. Only the user can approve that edit.
7. **Folder walk for `.md`**: two walks side by side in one file, differing on a folder named `x.md`.
8. **Repo-relative path**: one rule in JavaScript and Rust. They agree today, and no home can serve both.
9. **`review_delta`**: two pages define it; harmless.

Of the other eleven findings named as places, F204 is fixed and ten stand, with no copy written by this change (last section).

## Findings

- **Library/API or file**: `tomlctl/src/plan/authored.rs:67` `classify`, with `resolve` at 129; `tomlctl/src/plan/check.rs:331` `design_path`; `tomlctl/src/plan/target.rs:175` `parse`
- **Source**: the three bodies, read side by side
- **Evidence-grade**: high for the difference, low for anyone meeting it
- **Finding**: the change widened `classify` to any depth, so it now covers the same files as `design_path` by a different rule
- **Details**: A design file linked to `notes/x.md` is listed and opened by `authored.rs`, whose limit is the flow's folder, but `design_path` limits it to `design/`, so the digest and a worker's citation read it as absent. A path through a linked folder inside `design/` is the reverse: `design_path` takes it, `authored::read` refuses it. A `:` in a name is refused only by `classify`. `check.rs` is the better on where a file must resolve, since it is stricter and says why; `authored.rs` is the better on spelling. Keep one function in `authored.rs`, beside `design_files`, taking the resolved flow folder, since `authored.rs` must not consult the process root and `design_path` does through `authored_anchor`.
- **Counter**: a stated reason for the listing to show a linked design file that the digest leaves out; none was found in either file's comments.
- **Impact on plan / report**: a fix row over the three files. No flow here holds a linked design file, as far as the task 198 note says of nested ones, so nothing is urgent.

- **Library/API or file**: `tomlctl/src/review/query.rs:251` `show` and `tomlctl/src/review/query.rs:405` `refuse_unprinted`
- **Source**: both blocks
- **Evidence-grade**: high
- **Finding**: both filter `Role::ALL`, map to names, join them and print `use --for <roles>`
- **Details**: The new one ends `finder, orchestrator or report`, the older one `a, b, c`, so one command words the same advice two ways. The new join is better, since it reads as a choice. One private helper taking the test on a role, and returning the joined text, serves both. No other comma-and-`or` join exists in `tomlctl/src`; the other sites use a plain `join(" or ")`.
- **Counter**: a test asserting either message would have to change with it; a search of `tomlctl/tests` and `tomlctl/src/review` for their words found none.
- **Impact on plan / report**: a small fix in one file.

- **Library/API or file**: `claude/workflows/review-pipeline.js:205` and `:171`; `claude/agents/review-checker.md:65`; `claude/agents/review-verifier.md:60`
- **Source**: the prompts and the two Reproduce check sections
- **Evidence-grade**: high
- **Finding**: the change left judging to the checker's own section but the prompt still restates how to record, and the two disagree
- **Details**: The prompt accepts as `citation` "a file:line or a command and its decisive output"; the checker's body asks for the search and its result only. The payload path, the keys, the command and the return are in both. The agent body is the better text, since it also says what to do with a refused row, but the prompt alone knows the ids and paths. So the prompt should give values and the body the rule. The home in the block is the script because F173 already names it as owner. The verifier's prompt also restates its three verdicts at line 171, against step 3 of its body.
- **Counter**: if the agents are meant to work from the prompt alone when their body is out of date in a running session, the repeat is deliberate; no comment says so.
- **Impact on plan / report**: goes in one row with the next record, since both edit the script.

- **Library/API or file**: `claude/workflows/review-pipeline.js:171` `reproducePrompt` and `:205` `checkerReproducePrompt`
- **Source**: both template strings; open finding F173
- **Evidence-grade**: high
- **Finding**: the header lines, the sentence naming the row's keys and command, and the ban on other edits are written in each
- **Details**: The change rewrote line 205 but not the repeated part. Neither copy is better. F173 gives the edit, and also covers the two schemas at lines 141 and 174, which the change did not touch.
- **Counter**: the prompts would have to be meant to drift apart; both feed the same `tomlctl review reproduce`.
- **Impact on plan / report**: F173 is open, so a row that folds every site it names can close it.

- **Library/API or file**: `claude/skills/tomlctl/references/gates-config.md:172` and `claude/skills/tomlctl/references/plan-engine.md:211`
- **Source**: both passages against `milestone_config`, `tomlctl/src/plan/gate/list.rs:147`
- **Evidence-grade**: high
- **Finding**: `gates-config.md` says "among its files or writes"; `plan-engine.md` says among its `files`, or granted on a request
- **Details**: The code reads `HEAD` for a row's `files` or a granted path or write, so `plan-engine.md` is right. Put its wording in `gates-config.md`, which owns the fallback too, and have the `plan-engine.md` row link there. The change edited this paragraph for another fact and left the condition.
- **Counter**: "writes" could be read as a granted write, but a granted path is still missing.
- **Impact on plan / report**: a two-page wording fix.

- **Library/API or file**: `glimpse/CLAUDE.md:29` against `tomlctl/src/plan/authored.rs:231` `candidates`
- **Source**: the bullet's last sentence; `markdown_stats` at `glimpse/src/source/scan.rs:77`
- **Evidence-grade**: high
- **Finding**: the page says only the `.md` files directly in `design`; the code now takes any depth
- **Details**: The code is the better copy. Task 198's request for this file was denied, because a CLAUDE.md changes only on the user's word, and its note holds the replacement sentence. Naming `authored_paths` without the folder list would keep it from going stale again.
- **Counter**: none found; the sentence contradicts the changed code.
- **Impact on plan / report**: ask the user, do not mint a row without their word.

- **Library/API or file**: `tomlctl/src/plan/authored.rs:143` `md_names` and `:165` `design_files`
- **Source**: both bodies
- **Evidence-grade**: high for the difference, medium that it is worth a row
- **Finding**: the change moved `design_files` beside `md_names`, and both read a folder, pass over a missing one, word the same errors and keep `.md` names
- **Details**: `design_files` leaves out a folder named `x.md`; `md_names` keeps it. `list` drops it later through `resolve`, but the new `paths` hands it to glimpse, whose own walk used to leave it out. The effect is one needless stat. `design_files` is the better. A shared reader of one folder, returning its `.md` files and its subfolders, would serve both with no switch.
- **Counter**: a reader may prefer two short loops; the missed folder check could then be added to `md_names` alone.
- **Impact on plan / report**: can ride with the first record's row, which holds the same file.

- **Library/API or file**: `claude/workflows/implement-milestone.js:256` `repoRelative` and `tomlctl/src/plan/claims.rs:19` `escapes`
- **Source**: both bodies, with `canonical_path` and `absolute_anywhere`
- **Evidence-grade**: medium
- **Finding**: the script restates the Rust rule: no absolute path, drive letter, URL scheme or `..`, with empty and `.` segments dropped
- **Details**: Reading the cases in both tests, they agree. The script also refuses an entry that names nothing, which in Rust `check_repo_path` adds. The Rust one is the better, since it gives a reason, and owner entry O97 already names it. A Workflow script cannot call the binary, so there is no one home; a comment naming the Rust rule is the most that could be done.
- **Counter**: if the drain already passes every `needs_files` entry through a verb that applies `escapes`, the script's check could shrink; that path was not traced.
- **Impact on plan / report**: likely nothing to fix.

- **Library/API or file**: `claude/skills/tomlctl/references/plan-engine.md:39` and `claude/skills/plan-engine/references/approve.md:42`
- **Source**: both sentences
- **Evidence-grade**: high
- **Finding**: both define `review_delta` in nearly the same words
- **Details**: The change moved the first from `plan.md`. `approve.md` is the fuller, since it says a record written by `review apply` is not listed. The two do not contradict each other.
- **Counter**: the approve step may need the definition at hand, which would make the repeat deliberate.
- **Impact on plan / report**: no change needed.

## Places checked that the change did not write

Except for F204, these are older copies on both sides. They are left out of the block, because the question is about the change. All are open findings.

| Finding | State |
|---|---|
| F204 | Fixed by the change: `markdown_stats` has no folder list of its own any more |
| F171 | Stands: two hand-written catches in `review-pipeline.js`, untouched |
| F309 | Stands: `backlog/evidence.rs:74` and `plan/open.rs:175`. The new `files_of` calls `dir_for`, so it adds no copy |
| F298 | Stands: `backlog/check.rs:179` and the closure in `touches`, `backlog/query.rs:220` |
| F302 | Stands: `backlog/triage.rs:706`, `backlog/edit.rs:307`, `backlog/seen.rs:181` |
| F328 | Stands: `plan/view.rs:67`, `plan/target.rs:441` and `:448`, `plan/authored.rs:192` |
| F360 | Stands in the four functions it names, such as `io.rs:1401`. `ensure_parent_under_claude` now calls `path_under_root` |
| F492 | Stands, the edited `ensure_parent_under_claude` included, though its parent lines are old |
| F405 | Stands: `plan/gate/record.rs:1651` repeats the loop of `gate/run_dir.rs:712` |
| F447 | Stands: `Within`, `review/query.rs:566` |
| F463 | Stands: `excerpt`, `review/query.rs:640`, repeats `read_normalised`, `review/add.rs:670` |

Coverage: read the whole diff of the 35 changed files, the notes of tasks 195 to 204, `plan/authored.rs` up to its tests, and the parts of the other files each candidate rests on; the unchanged files listed in the question (`review-checker.md`, `tasks-store.md`, `plan/claims.rs`) only in part. `tomlctl owners list` was run with every path but its printout was cut, so the concern and owner of every entry in the whole record were read instead. O97 owns the repo-relative path rule, and O169 and O195 give what a Workflow asks a verifier to `review-pipeline.js`. O91 still names `tomlctl/src/backlog/schema.rs` for stamping the backlog store, which the change moved to `io.rs`, the owner in O164, so O91 is out of date. Searched for other fence readers, date stamps, comma-and-`or` joins, CRLF folds, `.md` walks, canonical `.claude` checks, null-tolerant text readers and the four moved documentation facts. No test or build was run. Ruled out: the stamp calls in the backlog files (one helper, `io::restamp`); the fence functions (one home now, `tasks/markdown.rs`); `text_or_empty` beside `row_string` (one names a payload place, the other a line, and callers choose how null reads); the `list.toml` header and rerun placeholders in the tomlctl pages (now links).
