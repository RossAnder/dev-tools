Verdict: Eight duplicates: four rules written twice or more in shipped code, two facts the docs state differently, and two small copies; the one to fix first is the latest-attempt lookup added at `tomlctl/src/tasks/update.rs:194`.

```toml sources
read_at = "2f735fb0db72b8eb09d4935e4d304a39752a3cff"
dirty = ["claude/skills/tomlctl/references/plan-duplicates.md", "claude/skills/tomlctl/references/plan-request.md", "claude/skills/tomlctl/references/plan-run.md", "claude/skills/tomlctl/references/plan-store.md", "tomlctl/README.md", "tomlctl/src/concern_owners.rs", "tomlctl/src/plan/change_size.rs", "tomlctl/src/plan/holders.rs", "tomlctl/src/plan/run_note.rs", "tomlctl/src/plan/schema.rs", "tomlctl/src/plan/schema_duplicates.rs", "tomlctl/src/plan/task_check.rs", "tomlctl/src/plan/view/usable.rs", "tomlctl/src/tasks/update.rs", "tomlctl/tests/plan_duplicates.rs"]

[[source]]
path = "tomlctl/src/tasks/update.rs"
line = 194
claim = "The commit stamp finds a task's latest attempt with its own rfind; readable_plan at 166 reads an unreadable plan store as none."

[[source]]
path = "tomlctl/src/plan/view/usable.rs"
line = 382
claim = "The worker view finds a task's latest attempt with the same rfind; names_by_file (267) and owner_entry (314) each gather values by a key in first-seen order."

[[source]]
path = "tomlctl/src/plan/emit.rs"
line = 187
claim = "The commit notes find a row's latest attempt with the same rfind."

[[source]]
path = "tomlctl/src/plan/run_look.rs"
line = 213
claim = "attempts_building uses the rfind with a milestone condition added."

[[source]]
path = "tomlctl/src/plan/task_check.rs"
line = 506
claim = "apply_corrections picks a task's unapplied requests and then their granted change items."

[[source]]
path = "tomlctl/src/plan/lane.rs"
line = 605
claim = "granted_paths picks a task's unapplied requests and then their granted path and writes items."

[[source]]
path = "tomlctl/src/plan/holders.rs"
line = 174
claim = "holder picks a row's unapplied requests and then their granted path items."

[[source]]
path = "tomlctl/src/plan/change_size.rs"
line = 57
claim = "count_lines reads --numstat -z records, with the path and a dash for a binary file."

[[source]]
path = "tomlctl/src/review/runs.rs"
line = 587
claim = "changed_lines reads --numstat lines without -z, with a dash for a binary file, and drops the path."

[[source]]
path = "tomlctl/src/tasks/remove.rs"
line = 85
claim = "plan_records_naming reads the plan store leniently and takes a failure as nothing to report."

[[source]]
path = "tomlctl/README.md"
line = 614
claim = "Says a binary without run_note_owns reads an entry with owns as a malformed block."

[[source]]
path = "claude/skills/tomlctl/references/plan-run.md"
line = 40
claim = "Says an entry with an unknown key is left out and the rest of the block is recorded."

[[source]]
path = "tomlctl/src/plan/run_note.rs"
line = 284
claim = "provides entries go through kept, which drops a refused entry and keeps the block; the code at HEAD does the same."

[[source]]
path = "claude/skills/tomlctl/references/plan-store.md"
line = 266
claim = "The stamp is the highest that any part of the store calls for."

[[source]]
path = "claude/skills/tomlctl/references/plan-duplicates.md"
line = 72
claim = "Says a store holding a duplicates row is stamped 13, or 16 with own."

[[source]]
path = "claude/skills/tomlctl/references/plan-request.md"
line = 108
claim = "Says a store holding accept or check on a change item is stamped 15."

[[source]]
path = "tomlctl/src/plan/schema_duplicates.rs"
line = 10
claim = "The module text gives the stamp of a store with a duplicates row as one of two versions."

[[source]]
path = "tomlctl/src/plan/schema.rs"
line = 827
claim = "write_version decides the stamp, highest first."

[[source]]
path = "tomlctl/src/concern_owners.rs"
line = 156
claim = "near gathers entries by a folded path key, with a filter on new keys."

[[source]]
path = "tomlctl/src/git_stdin.rs"
line = 37
claim = "Home of the helpers that run git; recorded owner of running git against one repository."

[[source]]
path = "tomlctl/tests/plan_duplicates.rs"
line = 474
claim = "The closure reading the store's schema_version is written out in two tests."

[[source]]
path = "claude/skills/implement-engine/references/shared-code.md"
claim = "Defines the four classes and says agreeing copies in tests and prose may stay."

[[source]]
path = ".claude/flows/v2-carry-forward/plan.toml"
line = 346
claim = "The plan decided that a test file is one whose path holds test or spec."
```

```toml duplicates
[[duplicate]]
what = "which recorded attempt is a task's latest"
copies = ["tomlctl/src/tasks/update.rs:194", "tomlctl/src/plan/view/usable.rs:382", "tomlctl/src/plan/emit.rs:187", "tomlctl/src/plan/run_look.rs:213"]
home = "tomlctl/src/plan/schema.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "which requests of a task the drain has not yet applied, the first step to its granted items"
copies = ["tomlctl/src/plan/task_check.rs:506", "tomlctl/src/plan/lane.rs:605", "tomlctl/src/plan/holders.rs:174"]
home = "tomlctl/src/plan/schema_request.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "reading the added and deleted counts of git's --numstat output, a binary file's dashes included"
copies = ["tomlctl/src/plan/change_size.rs:57", "tomlctl/src/review/runs.rs:596"]
home = "tomlctl/src/git_stdin.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "reading a flow's plan store after a task write has landed, a missing or unreadable one counting as none"
copies = ["tomlctl/src/tasks/update.rs:166", "tomlctl/src/tasks/remove.rs:85"]
home = "tomlctl/src/plan/store.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "what an older binary does with a [[provides]] entry that carries owns"
copies = ["tomlctl/README.md:614", "claude/skills/tomlctl/references/plan-run.md:40"]
home = "claude/skills/tomlctl/references/plan-run.md"
class = "differs"
shipped = false
older = true

[[duplicate]]
what = "which schema_version a plan store is stamped with"
copies = ["claude/skills/tomlctl/references/plan-duplicates.md:72", "claude/skills/tomlctl/references/plan-request.md:108", "tomlctl/src/plan/schema_duplicates.rs:10", "claude/skills/tomlctl/references/plan-store.md:266"]
home = "claude/skills/tomlctl/references/plan-store.md"
class = "differs"
shipped = false
older = true

[[duplicate]]
what = "gathering values under a key in first-seen order"
copies = ["tomlctl/src/plan/view/usable.rs:267", "tomlctl/src/plan/view/usable.rs:314"]
home = "tomlctl/src/plan/view/usable.rs"
class = "other"
shipped = true
older = false

[[duplicate]]
what = "a test closure that reads the plan store's schema_version"
copies = ["tomlctl/tests/plan_duplicates.rs:408", "tomlctl/tests/plan_duplicates.rs:474"]
home = "tomlctl/tests/plan_duplicates.rs"
class = "other"
shipped = false
older = true
```

## Answer

1. **Latest attempt** (`rule-twice`): four lookups. Home: a `PlanStore` method in `plan/schema.rs`.
2. **A task's unapplied requests** (`rule-twice`): three filters. Home: one function in `plan/schema_request.rs`; each caller keeps its own item kind.
3. **`--numstat` reading** (`rule-twice`): two readers. `change_size.rs` is the better; its record reader belongs in `git_stdin.rs`.
4. **Lenient plan read** (`rule-twice`): `tasks/update.rs` and `tasks/remove.rs`. Home: `plan/store.rs`.
5. **An old binary and `owns`** (`differs`): the README is wrong, `plan-run.md` is right.
6. **The store's stamp** (`differs`): two pages and a module text give one number where the highest applies. `plan-store.md` is right.
7. **Gathering by key** (`other`): twice inside `usable.rs`; optional.
8. **A test's version closure** (`other`): agreeing test code; may stay.

All three places reported by the workers are real duplicates.

## Findings

- **Library/API or file**: `tomlctl/src/tasks/update.rs:194` `record_owners`
- **Source**: `rg -n attempts tomlctl/src glimpse/src`; each site read
- **Evidence-grade**: high
- **Finding**: "The last stored attempt with this task id" is written at four sites; give `PlanStore` one method and call it.
- **Details**: `update.rs:194`, `view/usable.rs:378-382` and `emit.rs:187` are the same `rfind`. None is better than another, so take the plain form as `PlanStore::latest_attempt(task)`. `run_look.rs:210-213` also requires the attempt's milestone to match, so it can only move if that condition is not needed; otherwise leave it.
- **Counter**: Wrong if one reader is meant to pick by something other than store order; no comment at the sites says so.
- **Instances**: `update.rs:record_owners`, `usable.rs:built`, `emit.rs:commit_notes`, `run_look.rs:attempts_building`; sweep `attempts`; complete for tomlctl. glimpse lists all of a task's attempts and picks none.
- **Impact on plan / report**: fix; files `plan/schema.rs`, `tasks/update.rs`, `plan/view/usable.rs`, `plan/emit.rs`.

- **Library/API or file**: `tomlctl/src/plan/task_check.rs:503` `apply_corrections`
- **Source**: `rg -n '!request.applied' tomlctl/src/plan`; each site read
- **Evidence-grade**: high
- **Finding**: "Requests of this task that are not applied" is filtered three times; share that step only.
- **Details**: `lane.rs:602-613` (`granted_paths`) is the best base, since it already takes the request slice and a task id. Lift its first filter into a function yielding `&Request`. The callers then read different items: paths and writes, paths alone with the request id, and accept changes. Joining those would need a switch.
- **Counter**: Wrong if the three should count different requests as in force; their comments all say granted and not yet applied.
- **Instances**: `task_check.rs:506`, `lane.rs:605`, `holders.rs:174`; complete. `next.rs:178` asks about every task's requests, and `gate/list.rs:165` counts applied grants too, so neither is a copy.
- **Impact on plan / report**: fix; files `plan/schema_request.rs`, `plan/task_check.rs`, `plan/lane.rs`, `plan/holders.rs`.

- **Library/API or file**: `tomlctl/src/plan/change_size.rs:57` `ChangeSize::count_lines`
- **Source**: `rg -n 'numstat|name-status' tomlctl/src glimpse/src statusline/src`; both sites read
- **Evidence-grade**: high
- **Finding**: Two readers of `--numstat` counts in tomlctl; keep the newer one's record reader.
- **Details**: `runs.rs:596-604` splits lines and columns and has no path. `change_size.rs:57-78` reads `-z` records, follows renames and keeps the path, so it can serve both. Move the record reading to `git_stdin.rs` as an iterator of added, deleted and path; `changed_lines` adds `-z` and sums. The git calls stay apart: one is `git show` of a commit, the other `git diff` of a range.
- **Counter**: Not worth it if the shared iterator comes out longer than the nine lines it replaces in `runs.rs`. No behaviour differs today.
- **Instances**: the two sites; complete for tomlctl. `statusline/src/git.rs:144` is a third reader in a crate that does not link tomlctl, so it stays.
- **Impact on plan / report**: fix; files `git_stdin.rs`, `plan/change_size.rs`, `review/runs.rs`.

- **Library/API or file**: `tomlctl/src/tasks/update.rs:166` `readable_plan`
- **Source**: both functions read
- **Evidence-grade**: medium
- **Finding**: Two task verbs each spell out "read the plan store, and treat a failure as no store".
- **Details**: `remove.rs:85-99` builds the same `ReadIntegrityArgs` and drops the error. `readable_plan` is the better, being a named function, but it finds the store by slug while `remove.rs` has the task store's path. Put a function taking the plan store's path in `plan/store.rs`, and let `update.rs` resolve its slug first.
- **Counter**: Weak if the two ways of finding the path are kept apart for a reason; then only three lines are shared.
- **Instances**: the two sites. `emit.rs:512` `optional_plan` refuses an unreadable store, so it is a different rule.
- **Impact on plan / report**: small fix; files `plan/store.rs`, `tasks/update.rs`, `tasks/remove.rs`.

- **Library/API or file**: `tomlctl/README.md:614` row `run_note_owns`
- **Source**: `run_note.rs:284-287` and `kept`; `git show HEAD:tomlctl/src/plan/run_note.rs` lines 284-287 and 354
- **Evidence-grade**: high
- **Finding**: The README says a binary without `run_note_owns` reads the entry as a malformed block; it drops that entry and keeps the block.
- **Details**: At HEAD `provides` accepts four keys and refuses a fifth, and `kept` turns the refusal into a dropped entry. `plan-run.md:40-41` says so. Reword the README row to match.
- **Counter**: True only of a binary that also lacks `run_note_reuse`, for which `provides` itself is unknown; that row already says it.
- **Impact on plan / report**: one-line fix in `tomlctl/README.md`.

- **Library/API or file**: `claude/skills/tomlctl/references/plan-duplicates.md:72`
- **Source**: `schema.rs:827` `write_version`; `plan-store.md:266`
- **Evidence-grade**: high
- **Finding**: Pages give a fixed stamp for a store that holds one kind of record, where the highest stamp any part calls for applies.
- **Details**: A store with a duplicates row and a change item naming an accept entry is stamped 15, not the 13 this page gives. One with such a change item and a duplicate carrying `own` is stamped 16, not the 15 of `plan-request.md:108-109`. Write "at least", as `schema_request.rs:15` does, or link to `plan-store.md`. The text at `schema_duplicates.rs:10-13` needs the same.
- **Counter**: Harmless if readers take each number as the least; the pages do not say so.
- **Instances**: the three above were written or edited by this change. The same wording was already at `plan-run.md:120`, `plan-run.md:148` and `plan-request.md:147`; sweep `stamped` over `references/plan*.md`.
- **Impact on plan / report**: wording fix in three files, or six with the older lines.

- **Library/API or file**: `tomlctl/src/plan/view/usable.rs:267` `names_by_file`
- **Source**: both functions read
- **Evidence-grade**: high
- **Finding**: `names_by_file` and `owner_entry` hold the same find-or-push loop over a list of key and values.
- **Details**: The two are equal in quality. One private helper taking key and value pairs would serve both. `concern_owners.rs:156` `near` looks alike but folds its key and filters new ones, so leave it.
- **Counter**: Not worth it if the helper's signature is as long as the loop.
- **Impact on plan / report**: optional, for the cleanup round.

- **Library/API or file**: `tomlctl/tests/plan_duplicates.rs:474` `own_key_alone_raises_the_stamp`
- **Source**: compared with line 408
- **Evidence-grade**: high
- **Finding**: The `version` closure is the same in two tests of one file.
- **Details**: The older and newer are identical; a file-level function would hold it. `shared-code.md` lets agreeing test copies stay.
- **Counter**: None of the tests is wrong as it stands.
- **Impact on plan / report**: no change needed.

Coverage: read the whole diff of the named files and `change_size.rs` in full; read the compared parts of `runs.rs`, `survey.rs`, `lane.rs`, `emit.rs`, `run_look.rs`, `remove.rs`, `next.rs`, `gate/list.rs` and `page.rs`; ran `tomlctl owners list` with every changed file under `tomlctl/` and `claude/` as `--touching`. No build or test was run. Ruled out: `survey.rs` reading `--name-status` (it needs old paths and type changes, the new code only adds and deletes); `TEST_MARKS` against the review catalogue's `tests` globs (the plan decided the simple rule); closeness in `usable.rs` against the shared-word count in `page.rs` (different measures over one shared `telling_words`); the whitespace test in both anchor modules (one passes a label, the other searches a heading whole); the feature names in `mod.rs`, the README, `capabilities.md` and the test (each a required listing); `commit_src` in the tests (it calls the shared `empty_commit`); the symbol match, `percent`, `top_folder` and `unfinished_beside` (already moved to one home by this change).
