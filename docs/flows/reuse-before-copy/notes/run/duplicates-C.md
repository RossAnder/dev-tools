Verdict: Twenty duplicates in shipped code, six of which already behave differently: starting git (`tomlctl/src/plan/approve.rs:484`), an unquoted backslash before a line break (`tomlctl/src/gate/runner/mod.rs:1390`), a wrapper's tool name (`tomlctl/src/agents/audit.rs:1154`), a position after a path (`tomlctl/src/backlog/evidence.rs:212`), a row's missing commit (`tomlctl/src/plan/emit.rs:1500`) and an unknown key (`tomlctl/src/tasks/update.rs:375`).

```toml sources
read_at = "1abdb14d04d9dc7f246386a2ac399207f58a175b"
dirty = [
  "glimpse/src/hook.rs",
  "glimpse/src/rollup.rs",
  "glimpse/src/setup.rs",
  "tomlctl/src/agents/audit.rs",
  "tomlctl/src/agents/schema.rs",
  "tomlctl/src/backlog/add.rs",
  "tomlctl/src/backlog/check.rs",
  "tomlctl/src/backlog/convert.rs",
  "tomlctl/src/backlog/evidence.rs",
  "tomlctl/src/backlog/fields.rs",
  "tomlctl/src/backlog/seen.rs",
  "tomlctl/src/convert.rs",
  "tomlctl/src/errors.rs",
  "tomlctl/src/flow/active.rs",
  "tomlctl/src/flow/tracking.rs",
  "tomlctl/src/gate/base.rs",
  "tomlctl/src/gate/runner/mod.rs",
  "tomlctl/src/git_stdin.rs",
  "tomlctl/src/io.rs",
  "tomlctl/src/items/ndjson.rs",
  "tomlctl/src/layout.rs",
  "tomlctl/src/plan/approve.rs",
  "tomlctl/src/plan/checkpoint.rs",
  "tomlctl/src/plan/drift.rs",
  "tomlctl/src/plan/emit.rs",
  "tomlctl/src/plan/gate/list.rs",
  "tomlctl/src/plan/gate/record.rs",
  "tomlctl/src/plan/lane.rs",
  "tomlctl/src/plan/run_notes.rs",
  "tomlctl/src/plan/run_report.rs",
  "tomlctl/src/review/apply.rs",
  "tomlctl/src/review/bounds.rs",
  "tomlctl/src/review/escalation.rs",
  "tomlctl/src/review/reproduce.rs",
  "tomlctl/src/review/runs.rs",
  "tomlctl/src/review/settle.rs",
  "tomlctl/src/review/store.rs",
  "tomlctl/src/review/triage.rs",
  "tomlctl/src/tasks/milestones.rs",
  "tomlctl/src/tasks/schema.rs",
  "tomlctl/src/tasks/update.rs",
  "tomlctl/src/time.rs",
  "tomlctl/src/ui_capture.rs",
]

[[source]]
path = "tomlctl/src/git_stdin.rs"
line = 25
claim = "git_at clears a hook's variables; git_stdout, git_output, git_quiet and the two error builders sit beside it"

[[source]]
path = "tomlctl/src/plan/approve.rs"
line = 484
claim = "head_commit starts git by hand and honours GIT_DIR, while refuse_uncommitted before it reads through git_at"

[[source]]
path = "tomlctl/src/plan/emit.rs"
line = 106
claim = "HEAD's commit is read through git_at; line 1500 tests a row's commit untrimmed"

[[source]]
path = "tomlctl/src/gate/runner/mod.rs"
line = 1390
claim = "lex keeps a line break after an unquoted backslash; tool_name is at line 1316"

[[source]]
path = "tomlctl/src/agents/audit.rs"
line = 829
claim = "simple_commands drops the backslash and the line break; line 1154 works out a tool name by hand"

[[source]]
path = "tomlctl/src/backlog/evidence.rs"
line = 212
claim = "classify takes only digits after the last colon as a position"

[[source]]
path = "tomlctl/src/convert.rs"
line = 72
claim = "site_path also takes ranges and comma lists; distinct is at line 43"

[[source]]
path = "tomlctl/src/tasks/schema.rs"
line = 551
claim = "is_committed trims the commit; the shared lf is at line 1787"

[[source]]
path = "tomlctl/src/tasks/milestones.rs"
line = 265
claim = "is_started tests the commit untrimmed"

[[source]]
path = "tomlctl/src/plan/lane.rs"
line = 610
claim = "The same started-and-not-committed rule, trimmed; the latest-run query is at line 379"

[[source]]
path = "tomlctl/src/items/ndjson.rs"
line = 92
claim = "unknown_keys names every unknown key; row_string and row_strings are at lines 142 and 158"

[[source]]
path = "tomlctl/src/backlog/add.rs"
line = 107
claim = "common_git_dir; the private is_not_found is at line 787"

[[source]]
path = "tomlctl/src/plan/drift.rs"
line = 171
claim = "resolve gives the full sha of a rev or None; is_ancestor_of_head is at line 188"

[[source]]
path = "tomlctl/src/review/bounds.rs"
line = 436
claim = "is_ancestor with both commits as arguments; the flow folder names are spelt at lines 500 to 506"

[[source]]
path = "tomlctl/src/plan/run_notes.rs"
line = 75
claim = "latest_run holds the same query and two refusals as lane_check"

[[source]]
path = "tomlctl/src/plan/gate/record.rs"
line = 1482
claim = "milestone_files, whose query whitespace_round in list.rs line 66 repeats"

[[source]]
path = "tomlctl/src/io.rs"
line = 1071
claim = "The shared is_not_found"

[[source]]
path = "tomlctl/src/backlog/fields.rs"
line = 241
claim = "Given::from_json words the same three wrong-type refusals as ndjson.rs; line 330 is a refusal closure"

[[source]]
path = "tomlctl/src/review/triage.rs"
line = 472
claim = "distinct_ids, whose body apply.rs line 186 repeats"

[[source]]
path = "glimpse/src/rollup.rs"
line = 205
claim = "epoch_seconds, zero for a clock before the epoch"

[[source]]
path = "tomlctl/src/layout.rs"
line = 20
claim = "FLOWS_DIR and DOCS_FLOWS_DIR, public since this change"

[[source]]
path = "tomlctl/src/time.rs"
line = 84
claim = "as_date and instant, which review/settle.rs line 398 repeats together"

[[source]]
path = "tomlctl/src/review/store.rs"
line = 1538
claim = "read_args builds the strict read a write verb makes"

[[source]]
path = "tomlctl/src/errors.rs"
line = 126
claim = "refusal, the validation error that is its message alone"
```

```toml duplicates
[[duplicate]]
what = "Reading HEAD's commit of the repository at a root: one copy starts git by hand and honours an exported GIT_DIR, the other clears it"
copies = ["tomlctl/src/plan/approve.rs:478", "tomlctl/src/plan/emit.rs:106"]
home = "tomlctl/src/git_stdin.rs"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "What an unquoted backslash before a line break means in a shell command"
copies = ["tomlctl/src/gate/runner/mod.rs:1390", "tomlctl/src/agents/audit.rs:829"]
home = "tomlctl/src/gate/runner/mod.rs"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "The tool a command word names, less its folder and executable suffix"
copies = ["tomlctl/src/gate/runner/mod.rs:1316", "tomlctl/src/agents/audit.rs:1154"]
home = "tomlctl/src/gate/runner/mod.rs"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "Recognising a line, range, column or comma list written after a path"
copies = ["tomlctl/src/convert.rs:72", "tomlctl/src/backlog/evidence.rs:212"]
home = "tomlctl/src/convert.rs"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "Whether a task row is still without a commit, a blank commit counting as none in some places and as a commit in others"
copies = ["tomlctl/src/tasks/schema.rs:551", "tomlctl/src/plan/emit.rs:1500", "tomlctl/src/plan/next.rs:158", "tomlctl/src/plan/next.rs:349", "tomlctl/src/tasks/milestones.rs:265", "tomlctl/src/plan/lane.rs:610"]
home = "tomlctl/src/tasks/schema.rs"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "Refusing an unknown key of a JSON row: some copies name the first one only, in their own words, others every one"
copies = ["tomlctl/src/items/ndjson.rs:92", "tomlctl/src/tasks/update.rs:375", "tomlctl/src/tasks/add.rs:893", "tomlctl/src/backlog/seen.rs:175", "tomlctl/src/backlog/check.rs:629", "tomlctl/src/review/escalation.rs:231", "tomlctl/src/review/reproduce.rs:185"]
home = "tomlctl/src/items/ndjson.rs"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "Asking git for the directory a repository's worktrees share and joining its answer onto the root"
copies = ["tomlctl/src/backlog/add.rs:107", "tomlctl/src/flow/active.rs:76", "tomlctl/src/flow/tracking.rs:223", "tomlctl/src/backlog/convert.rs:161"]
home = "tomlctl/src/git_stdin.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "Resolving a revision to the full sha of a commit with git rev-parse"
copies = ["tomlctl/src/plan/drift.rs:171", "tomlctl/src/review/runs.rs:472", "tomlctl/src/gate/base.rs:801"]
home = "tomlctl/src/git_stdin.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "Whether one commit is an ancestor of another, exit 1 being no and anything higher an error"
copies = ["tomlctl/src/review/bounds.rs:436", "tomlctl/src/plan/drift.rs:188"]
home = "tomlctl/src/git_stdin.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "Finding a milestone's latest unskipped implement run, and refusing a missing one or one without task ids"
copies = ["tomlctl/src/plan/run_notes.rs:75", "tomlctl/src/plan/lane.rs:379", "tomlctl/src/plan/run_report.rs:173"]
home = "tomlctl/src/plan/checkpoint.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "Gathering the normalised paths a milestone's rows name, for the digests of a gate run"
copies = ["tomlctl/src/plan/gate/record.rs:1482", "tomlctl/src/plan/gate/list.rs:66"]
home = "tomlctl/src/plan/gate/list.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "Turning CRLF and a lone carriage return of a stored text into LF"
copies = ["tomlctl/src/tasks/schema.rs:1787", "tomlctl/src/agents/schema.rs:626"]
home = "tomlctl/src/tasks/schema.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "Whether an error is tagged not found"
copies = ["tomlctl/src/io.rs:1071", "tomlctl/src/backlog/add.rs:787"]
home = "tomlctl/src/io.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "Reading a JSON text or list of texts and wording a wrong type"
copies = ["tomlctl/src/items/ndjson.rs:142", "tomlctl/src/items/ndjson.rs:158", "tomlctl/src/backlog/fields.rs:241"]
home = "tomlctl/src/items/ndjson.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "Trimming the finding ids given, dropping blanks and repeats, and refusing an empty list"
copies = ["tomlctl/src/review/triage.rs:472", "tomlctl/src/review/apply.rs:186"]
home = "tomlctl/src/review/mod.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "Turning the system clock into epoch seconds, zero before the epoch"
copies = ["glimpse/src/rollup.rs:205", "glimpse/src/hook.rs:120", "glimpse/src/setup.rs:71", "glimpse/src/app.rs:1251"]
home = "glimpse/src/rollup.rs"
class = "passed-over"
shipped = true
older = true

[[duplicate]]
what = "The names of the two flow folders, spelt out beside the constants that hold them"
copies = ["tomlctl/src/layout.rs:20", "tomlctl/src/flow/tracking.rs:44", "tomlctl/src/review/bounds.rs:500", "tomlctl/src/review/bounds.rs:506", "tomlctl/src/review/cover.rs:144", "tomlctl/src/review/target.rs:29", "tomlctl/src/review/tier.rs:579", "tomlctl/src/review/tier.rs:607", "tomlctl/src/review/schedule.rs:1004", "xtask/src/migrate/apply.rs:213", "xtask/src/migrate/apply.rs:229", "xtask/src/migrate/apply.rs:326", "xtask/src/migrate/apply.rs:384", "xtask/src/migrate/apply.rs:395", "xtask/src/migrate/classify.rs:152", "xtask/src/migrate/classify.rs:165", "xtask/src/migrate/classify.rs:221", "xtask/src/migrate/classify.rs:224", "xtask/src/migrate/classify.rs:394", "xtask/src/migrate/classify.rs:712"]
home = "tomlctl/src/layout.rs"
class = "passed-over"
shipped = true
older = true

[[duplicate]]
what = "Reading a stored date, native or quoted, as an instant"
copies = ["tomlctl/src/time.rs:84", "tomlctl/src/review/settle.rs:398"]
home = "tomlctl/src/time.rs"
class = "passed-over"
shipped = true
older = true

[[duplicate]]
what = "Building the strict read flags a write verb loads a store with before it writes"
copies = ["tomlctl/src/review/store.rs:1538", "tomlctl/src/plan/records.rs:442", "tomlctl/src/plan/milestone.rs:1309", "tomlctl/src/tasks/store.rs:133", "tomlctl/src/tasks/update.rs:1515"]
home = "tomlctl/src/cli/dispatch.rs"
class = "passed-over"
shipped = true
older = true

[[duplicate]]
what = "Building a validation refusal that is its message alone"
copies = ["tomlctl/src/errors.rs:126", "tomlctl/src/backlog/fields.rs:330", "tomlctl/src/ui_capture.rs:106", "tomlctl/src/plan/surface_brief.rs:241"]
home = "tomlctl/src/errors.rs"
class = "passed-over"
shipped = true
older = true
```

## Answer

Twenty duplicates, all in shipped code, numbered below in the order of the block.

- **Already differ (1 to 6):** reading HEAD under an exported `GIT_DIR`, a backslash before a line break, a wrapper's tool name, a position after a path, a row's missing commit, and an unknown key.
- **Written twice (7 to 15):** the shared git directory, a rev's commit, the ancestor test, the latest implement run, a milestone's files, `lf`, `is_not_found`, a JSON text or list, and the finding ids given.
- **A helper passed over (16 to 20):** `rollup::epoch_seconds`, the names in `layout.rs`, `time::as_date` with `instant`, `review::store::read_args` and `errors::refusal`.

Every place the workers reported is borne out. Numbers 7 to 9 share one home, `git_stdin.rs`, as does 1.
The one with the widest reach is 11: a change to one copy silently stops the whitespace-only carry of a gate round.
The weakest are 5, which needs a hand-edited blank commit to show, and 19 and 20, which are a few lines each.
No duplicate in prose or tests disagrees.

## Findings

**1. HEAD's commit**

- **Library/API or file**: `tomlctl/src/plan/approve.rs:478` `head_commit`; `tomlctl/src/plan/emit.rs:106`
- **Source**: both functions, and `refuse_uncommitted` at `approve.rs:433`
- **Evidence-grade**: high
- **Finding**: `head_commit` builds `git -C root` by hand, so an exported `GIT_DIR` picks the repository; `emit.rs` asks the same through `git_at`, which clears it.
- **Details**: Within `plan approve`, the uncommitted-files check now reads the repository at the root, while the stamp can come from another. The better copy is `emit.rs`, through `git_at`. `loose_head` stays, since it only spares a process, and its `GIT_DIR` test goes.
- **Counter**: Commit 9b1dd91b falls back to `rev-parse` for `GIT_DIR` on purpose; if approving through an exported `GIT_DIR` is wanted, the uncommitted check is the side to change.
- **Impact on plan / report**: fix row; files `approve.rs`, `emit.rs`, `git_stdin.rs`.

**2. Backslash before a line break**

- **Library/API or file**: `tomlctl/src/gate/runner/mod.rs:1390` `lex`; `tomlctl/src/agents/audit.rs:829` `simple_commands`
- **Source**: both match arms
- **Evidence-grade**: high
- **Finding**: `lex` pushes the line break into the word; `simple_commands` drops both characters, as a shell does.
- **Details**: The better copy is `audit.rs`. This change shared the quoted case as `quoted_backslash` (`mod.rs:1326`) and left the unquoted one apart; a sibling helper there, called from both, fits. In `lex`, a lone continuation must not open a word either. The two lexers as a whole stay two: one marks expansions, the other reads redirects.
- **Counter**: It would not matter if no gate or accept command ever spans lines with a backslash.
- **Impact on plan / report**: fix row; the same two files as 3.

**3. Tool name of a wrapper**

- **Library/API or file**: `tomlctl/src/gate/runner/mod.rs:1316` `tool_name`; `tomlctl/src/agents/audit.rs:1154` in `without_wrappers`
- **Source**: both bodies
- **Evidence-grade**: high
- **Finding**: `without_wrappers` splits at `/` only and keeps `.exe`, so `timeout.exe` and `C:\bin\timeout` are not dropped.
- **Details**: `tool_name` is the better copy, and every other name test in `audit.rs` already calls it. `run_report.rs:535` now depends on `without_wrappers` too.
- **Counter**: An assignment word such as `X=a/time` would also be read by its last part, as it is today, so the swap changes nothing there.
- **Impact on plan / report**: fix row, one line.

**4. Position after a path**

- **Library/API or file**: `tomlctl/src/convert.rs:72` `site_path`; `tomlctl/src/backlog/evidence.rs:212` `classify`
- **Source**: both bodies
- **Evidence-grade**: high
- **Finding**: `classify` misses `a.rs:3-9` and `a.rs:1,5-9`, which then read as "not a filename" instead of a source pointer.
- **Details**: `site_path` is the better copy. A name is a source pointer when `site_path(name)` is shorter than the name.
- **Counter**: `classify` trims decoration first, so the call must take the trimmed name.
- **Impact on plan / report**: fix row.

**5. A row without a commit**

- **Library/API or file**: `tomlctl/src/tasks/schema.rs:551` `is_committed`; untrimmed at `plan/emit.rs:1500`, `plan/next.rs:158`, `plan/next.rs:349`, `tasks/milestones.rs:265`
- **Source**: `rg 'commit(\.trim\(\))?\.is_empty\(\)' tomlctl/src`
- **Evidence-grade**: high
- **Finding**: A blank commit counts as no commit in `is_committed` and as one in the four untrimmed tests.
- **Details**: The trimmed form is the better one, and the test at `schema.rs:1895` asserts it. `milestones.rs:265` and `lane.rs:610` also write the same rule twice, a started row not yet committed, and differ on the trim. A `TaskRow` method beside `is_committed` serves all.
- **Counter**: `tasks update` refuses a commit that is not hex, so only a hand edit stores a blank one.
- **Instances**: the copies in the block, plus trimmed tests at `plan/drift.rs:432`, `tasks/remove.rs:247` and `review/schedule.rs:1335`; complete for `tomlctl/src`.
- **Impact on plan / report**: fix row, low urgency.

**6. Unknown key of a row**

- **Library/API or file**: `tomlctl/src/items/ndjson.rs:92` `unknown_keys` and `:114` `check_row_keys`
- **Source**: `rg 'unknown (key|field)' tomlctl/src`
- **Evidence-grade**: high
- **Finding**: Four copies stop at the first unknown key and two list each in a reason of its own, all in other words than the shared helper.
- **Details**: `unknown_keys` is the better copy, since one try names every stray key. `seen.rs`, `backlog/check.rs` and `tasks/add.rs` can call `check_row_keys` as it stands. `update.rs` must keep its hints for `spec.` and `set` fields before the shared words, and `escalation.rs` and `reproduce.rs` push the text into their reasons.
- **Counter**: Tests assert some present words, such as `update.rs:1857` and `reproduce.rs:489`, so they move with the fix.
- **Instances**: the seven in the block. Left out: `backlog/add.rs:690`, whose rule is any field a row stores; `tasks/add.rs:547` and `tasks/surfaces.rs:238`, which name a place inside a row; and the readers of TOML tables.
- **Impact on plan / report**: fix row.

**7. Shared git directory**

- **Library/API or file**: `tomlctl/src/backlog/add.rs:107` `common_git_dir`; `flow/active.rs:76`; `flow/tracking.rs:223`; `backlog/convert.rs:161`
- **Source**: `rg 'git-common-dir' tomlctl/src`
- **Evidence-grade**: high
- **Finding**: Four places ask git and join its relative answer onto the root.
- **Details**: `common_git_dir` is the better copy: it is a function of its own and resolves links. `tracking.rs` also tests `is_absolute` by hand, which `join` already covers. `tracking.rs` reports git's failure where the others give none, so it needs its own refusal. `active.rs` can make a second git call or keep its combined one.
- **Counter**: `active.rs` reads two answers from one process; if that cost matters, it stays apart.
- **Impact on plan / report**: fix row; home `git_stdin.rs`.

**8. A rev's commit**

- **Library/API or file**: `tomlctl/src/plan/drift.rs:171` `resolve`; `review/runs.rs:472` `resolve_rev`; `gate/base.rs:801` `resolve_rev`
- **Source**: the three bodies
- **Evidence-grade**: high
- **Finding**: The same `rev-parse --verify --quiet --end-of-options <rev>^{commit}` and the same reading of it stand in three places.
- **Details**: `drift.rs` is the better copy, since it returns `None` and leaves the refusal to the caller; the other two keep their own words around it. `tasks/update.rs:234` is apart: it takes hex only and shows git's stderr.
- **Counter**: None found; the three argument lists are equal.
- **Impact on plan / report**: fix row; home `git_stdin.rs`.

**9. Ancestor test**

- **Library/API or file**: `tomlctl/src/review/bounds.rs:436` `is_ancestor`; `plan/drift.rs:188` `is_ancestor_of_head`
- **Source**: both bodies, which share even their doc comment
- **Evidence-grade**: high
- **Finding**: One rule on the exit status is written twice.
- **Details**: `bounds.rs` is the better copy, since it takes both commits; `drift.rs` passes `HEAD`. `plan/checkpoint.rs:241` is no copy: its comment says a stamp naming no commit is no ancestor, so it reads every failure as no.
- **Counter**: `drift.rs` names the sha in its error, which the shared one should keep.
- **Impact on plan / report**: fix row; home `git_stdin.rs`.

**10. Latest implement run**

- **Library/API or file**: `tomlctl/src/plan/run_notes.rs:75` `latest_run`; `plan/lane.rs:379`; `plan/run_report.rs:173` `latest_run`
- **Source**: the three bodies
- **Evidence-grade**: high
- **Finding**: The query stands three times, and its two refusals twice, word for word.
- **Details**: `run_report.rs` has the better query, since it returns the run; `run_notes.rs` has the refusals in a function. Put both in `checkpoint.rs`, beside `implement_step` and `first_launch`. `progress.rs:212` differs on purpose: it drops abandoned runs.
- **Counter**: `run_report.rs` accepts a missing run, so it needs the query without the refusals.
- **Impact on plan / report**: fix row.

**11. Paths a milestone's rows name**

- **Library/API or file**: `tomlctl/src/plan/gate/record.rs:1482` `milestone_files`; `plan/gate/list.rs:66`
- **Source**: both bodies
- **Evidence-grade**: high
- **Finding**: One writes the digests a failing run stores, the other looks them up by path, and each gathers the paths itself.
- **Details**: `milestone_files` is the better copy, being a function. Its home is `list.rs`, which `record.rs` already calls. A path normalised differently in one copy is not found, and the round is no longer carried.
- **Counter**: None; the two queries are equal today.
- **Impact on plan / report**: fix row.

**12. Line endings of stored text**

- **Library/API or file**: `tomlctl/src/tasks/schema.rs:1787` `lf`; `tomlctl/src/agents/schema.rs:626` `lf`
- **Source**: both bodies, which are equal
- **Evidence-grade**: high
- **Finding**: The agents store keeps a private copy of the shared `lf`.
- **Details**: The shared one is the better, being visible and used by the plan schemas. `str_or` beside it (`agents/schema.rs:634`, `tasks/schema.rs:1795`) is also equal and can go the same way. `glimpse/src/source/doc.rs:196` is apart: it leaves a lone carriage return.
- **Counter**: None found.
- **Impact on plan / report**: fix row.

**13. Not found**

- **Library/API or file**: `tomlctl/src/io.rs:1071` `is_not_found`; `tomlctl/src/backlog/add.rs:787`
- **Source**: both bodies, which are equal
- **Evidence-grade**: high
- **Finding**: `preview_doc` calls a private copy of a helper that is already visible to it.
- **Details**: Keep `io.rs`; `json.rs` now calls it.
- **Counter**: None found.
- **Impact on plan / report**: fix row.

**14. JSON text or list**

- **Library/API or file**: `tomlctl/src/items/ndjson.rs:142` `row_string` and `:158` `row_strings`; `tomlctl/src/backlog/fields.rs:241` `Given::from_json`
- **Source**: the three bodies
- **Evidence-grade**: high
- **Finding**: The same three wrong-type messages are worded in both files.
- **Details**: The better split is that of `from_json`, which returns the message alone; `row_string` and `row_strings` then add the line through `row_err`. Put the two readers in `ndjson.rs` and call them from `from_json`, which keeps its own `null` rule.
- **Counter**: The backlog reads `null` as cleared, so the shared part must start after that case.
- **Impact on plan / report**: fix row.

**15. Finding ids given**

- **Library/API or file**: `tomlctl/src/review/triage.rs:472` `distinct_ids`; `tomlctl/src/review/apply.rs:186`
- **Source**: both bodies
- **Evidence-grade**: high
- **Finding**: `review apply` writes out what `distinct_ids` does, refusal included, and both filter repeats by hand beside `convert::distinct`.
- **Details**: `distinct_ids` is the better copy; it needs the verb as an argument and `convert::distinct` inside. `review/query.rs:221` trims only and keeps repeats, and is apart.
- **Counter**: None found.
- **Impact on plan / report**: fix row.

**16. Clock to epoch seconds**

- **Library/API or file**: `glimpse/src/rollup.rs:205` `epoch_seconds`; `glimpse/src/hook.rs:120`; `glimpse/src/setup.rs:71`; `glimpse/src/app.rs:1251`
- **Source**: `rg 'UNIX_EPOCH' glimpse/src`
- **Evidence-grade**: high
- **Finding**: Three callers write out the helper this change added.
- **Details**: The helper is the better copy. The workers named `hook.rs`; `setup.rs` and `app.rs` are two more.
- **Counter**: None found; all give zero before the epoch.
- **Impact on plan / report**: fix row; `app.rs` is outside the milestone's files.

**17. Names of the flow folders**

- **Library/API or file**: `tomlctl/src/layout.rs:20` `FLOWS_DIR` and `:22` `DOCS_FLOWS_DIR`
- **Source**: `rg '\.claude/flows|docs/flows'` over `tomlctl/src` and `xtask/src`
- **Evidence-grade**: high
- **Finding**: Shipped code still spells both names, though the change moved most users to the constants.
- **Details**: The constants are the better copy, and `layout.rs` is the recorded owner of repo-level store paths. In `review/`, `claims::FlowPaths` already gives `store_dir` and `docs_dir` for a slug. `xtask` can reach the public constants and already uses `layout::REPO_STORES`.
- **Counter**: `xtask` migrates old layouts; a name it reads from an old layout should stay literal, though these are the present ones.
- **Instances**: the copies in the block; complete for shipped code in the two crates by the search above, tests, comments, and the default globs of `agents/guard.rs:162` and `sweep.rs:56` left out.
- **Impact on plan / report**: fix row; `review/tier.rs` is outside the milestone's files.

**18. A stored date as an instant**

- **Library/API or file**: `tomlctl/src/time.rs:84` `as_date` and `instant`; `tomlctl/src/review/settle.rs:398` `proposal_at`
- **Source**: the three bodies
- **Evidence-grade**: high
- **Finding**: `proposal_at` writes out `as_date` followed by `instant`.
- **Details**: The pair in `time.rs` is the better copy and the recorded owner of the concern.
- **Counter**: A quoted time that jiff reads and TOML does not would stop counting; the verb itself stores a native datetime.
- **Impact on plan / report**: fix row.

**19. Strict read flags**

- **Library/API or file**: `tomlctl/src/review/store.rs:1538` `read_args`
- **Source**: `rg 'strict_read: true' tomlctl/src`
- **Evidence-grade**: high
- **Finding**: Four more write verbs build the same two flags by hand.
- **Details**: `read_args` is the better copy but only `review` can see it; beside `read_integrity_opts` in `cli/dispatch.rs:41` every group could. `plan/milestone.rs:1303` could call `store::load_tasks` instead, which differs only in asking for a plan store when the task store is missing.
- **Counter**: Two fields are little to repeat; dropping this one costs nothing now.
- **Impact on plan / report**: fix row, or drop.

**20. Plain refusal**

- **Library/API or file**: `tomlctl/src/errors.rs:126` `refusal`
- **Source**: a search for closures over `tagged_err(ErrorKind::Validation, None, ..)`
- **Evidence-grade**: high
- **Finding**: Three closures build what `refusal` builds.
- **Details**: `refusal` is the better copy. Direct calls of `tagged_err` with the same first two arguments remain in many files, and are uses of the constructor rather than copies of the helper.
- **Counter**: None found; the result is the same error.
- **Impact on plan / report**: fix row, or drop; `surface_brief.rs` is outside the milestone's files.

Coverage: read every added line of shipped code in the diff, by its non-test part, the whole prose diff, the owner entries' concerns, the workers' reuse and tangential reports, and the full body of each function cited; of the added tests, only their names, so a repeated test setup may be missed. No build or test was run. Ruled out: `plan/gate/blocks.rs:77`, `migrate_support.rs:423` and `payload.rs:174`, refusals that carry an argument or a file; `json.rs` `mutate_json` beside `io::mutate_doc_conditional`, two document types with their own reading and writing; the text and list readers of `config_fields.rs`, `gate/run_dir.rs` and `review/survey.rs`, which differ on trimming, blanks and a single string; the path globs of the config files beside the detector globs, which match by other rules; `glimpse`'s `format_elapsed`, documented as shorter than `fmt::duration`; the `--ndjson` and `--id` sentences of the reference pages, which agree with the help. Seen outside the question: `plan/request.rs:573` and `tasks/snapshot.rs:217` read an optional file alike, both untouched by this change.
