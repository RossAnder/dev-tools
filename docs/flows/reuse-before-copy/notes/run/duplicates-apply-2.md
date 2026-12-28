Verdict: Ten duplicates remain. Seven are in shipped code, led by three that already differ or invite drift: `git status` read twice (`xtask/src/migrate/classify.rs:747`), the end of a shell word found twice (`tomlctl/src/agents/audit.rs:1202`) and the read of a JSON file before a write (`tomlctl/src/json.rs:441`). Two are in docs and one in tests.

```toml sources
read_at = "9259e04ad2b732e4f2511b516a3edda03770a745"
dirty = ["claude/skills/implement-engine/references/area-cleanup.md", "claude/skills/plan-engine/references/elaborate.md", "claude/skills/tomlctl/references/agents.md", "claude/skills/tomlctl/references/plan-run.md", "glimpse/src/view/links.rs", "glimpse/src/view/selector.rs", "glimpse/src/view/themes.rs", "tomlctl/src/agents/audit.rs", "tomlctl/src/gate/runner/mod.rs", "tomlctl/src/gates_config.rs", "tomlctl/src/generated.rs", "tomlctl/src/io.rs", "tomlctl/src/json.rs", "tomlctl/src/layout.rs", "tomlctl/src/migrate_support.rs", "tomlctl/src/ui_capture.rs", "tomlctl/tests/json.rs", "xtask/src/migrate/apply.rs", "xtask/src/migrate/classify.rs"]

[[source]]
path = "xtask/src/migrate/classify.rs"
line = 747
claim = "dirty_paths runs and parses git status itself, and drops the old path of a rename"

[[source]]
path = "tomlctl/src/plan/worktree.rs"
line = 21
claim = "git_status and status_entries make the same read with --no-renames, so both paths of a rename are reported"

[[source]]
path = "tomlctl/src/migrate_support.rs"
line = 20
claim = "the change already exports git_at to xtask from here"

[[source]]
path = "tomlctl/src/agents/audit.rs"
line = 1202
claim = "after_shell_word finds where a shell word ends, and only whitespace ends it"

[[source]]
path = "tomlctl/src/gate/runner/mod.rs"
line = 1344
claim = "lex reads the same quotes and backslashes, and an operator also ends a word"

[[source]]
path = "tomlctl/src/json.rs"
line = 441
claim = "the two dry runs and mutate_json each verify the sidecar and then read the file or {}"

[[source]]
path = "tomlctl/src/gates_config.rs"
line = 367
claim = "the gates config compiles its paths globs itself"

[[source]]
path = "tomlctl/src/generated.rs"
line = 44
claim = "PathGlobs::new compiles a config's paths globs"

[[source]]
path = "tomlctl/src/ui_capture.rs"
line = 18
claim = "the capture config was moved to PathGlobs by this change"

[[source]]
path = "tomlctl/src/layout.rs"
line = 27
claim = "TASKS_FILE and PLAN_FILE are declared public here"

[[source]]
path = "xtask/src/migrate/apply.rs"
line = 332
claim = "the migration's verify step spells plan.toml and tasks.toml by hand"

[[source]]
path = "tomlctl/src/io.rs"
line = 904
claim = "backlog.toml is spelled by hand beside three names now read from layout.rs"

[[source]]
path = "glimpse/src/view/selector.rs"
line = 81
claim = "the selector sizes, centres, clears and frames its box"

[[source]]
path = "glimpse/src/view/themes.rs"
line = 81
claim = "the theme picker does the same with the same lines"

[[source]]
path = "glimpse/src/view/links.rs"
line = 69
claim = "the links list does the same, with a checked conversion to u16"

[[source]]
path = "glimpse/src/view/legend.rs"
line = 89
claim = "the legend does the same, one column wider and with no title width"

[[source]]
path = "claude/skills/plan-engine/references/elaborate.md"
line = 240
claim = "a removed row's backlog item is reopened only when no other row closes it"

[[source]]
path = "claude/skills/implement-engine/references/area-cleanup.md"
line = 216
claim = "a removed row's backlog item is reopened with no look for another row"

[[source]]
path = "claude/skills/backlog-capture/references/in-a-flow.md"
line = 70
claim = "the page on how a flow handles backlog items already names the reopen call"

[[source]]
path = "claude/skills/tomlctl/references/agents.md"
line = 140
claim = "agents audit lists the wrapper words it drops"

[[source]]
path = "claude/skills/tomlctl/references/plan-run.md"
line = 249
claim = "plan run report lists the same words beside its link to agents audit"

[[source]]
path = "tomlctl/tests/json.rs"
line = 310
claim = "the new tests build the command by hand"

[[source]]
path = "tomlctl/tests/common/mod.rs"
line = 770
claim = "cli builds the same command with the same two variables"
```

```toml duplicates
[[duplicate]]
what = "Which paths of a repository git reports as changed or untracked: the git status call and the parsing of its -z output"
copies = ["xtask/src/migrate/classify.rs:747", "tomlctl/src/plan/worktree.rs:21", "tomlctl/src/plan/worktree.rs:40"]
home = "tomlctl/src/plan/worktree.rs"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "Where a shell word ends, given its quotes and backslashes"
copies = ["tomlctl/src/agents/audit.rs:1202", "tomlctl/src/gate/runner/mod.rs:1344"]
home = "tomlctl/src/gate/runner/mod.rs"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "Whether to reopen the backlog item a removed task row was to close"
copies = ["claude/skills/plan-engine/references/elaborate.md:240", "claude/skills/implement-engine/references/area-cleanup.md:216"]
home = "claude/skills/backlog-capture/references/in-a-flow.md"
class = "differs"
shipped = false
older = true

[[duplicate]]
what = "How json set and json unset read the file they are to change: verify the sidecar, then read it, a missing file being {} unless --no-create"
copies = ["tomlctl/src/json.rs:328", "tomlctl/src/json.rs:441", "tomlctl/src/json.rs:448"]
home = "tomlctl/src/json.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "The size, centring, clearing and frame of a glimpse box that fits its lines and title"
copies = ["glimpse/src/view/selector.rs:81", "glimpse/src/view/themes.rs:81", "glimpse/src/view/links.rs:69", "glimpse/src/view/legend.rs:89"]
home = "glimpse/src/view/panel.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "Compiling a config's paths globs into one set, with the error naming the bad glob"
copies = ["tomlctl/src/gates_config.rs:367", "tomlctl/src/generated.rs:44"]
home = "tomlctl/src/generated.rs"
class = "passed-over"
shipped = true
older = true

[[duplicate]]
what = "The file names plan.toml and tasks.toml of a flow's stores"
copies = ["tomlctl/src/layout.rs:27", "tomlctl/src/layout.rs:29", "xtask/src/migrate/apply.rs:233", "xtask/src/migrate/apply.rs:332", "xtask/src/migrate/apply.rs:334", "xtask/src/migrate/apply.rs:337", "xtask/src/migrate/apply.rs:339", "xtask/src/migrate/apply.rs:341", "xtask/src/migrate/apply.rs:348", "xtask/src/migrate/classify.rs:203", "xtask/src/migrate/classify.rs:425", "xtask/src/migrate/classify.rs:441"]
home = "tomlctl/src/layout.rs"
class = "passed-over"
shipped = true
older = true

[[duplicate]]
what = "The file name backlog.toml of the backlog store"
copies = ["tomlctl/src/layout.rs:65", "tomlctl/src/io.rs:904", "tomlctl/src/io.rs:962"]
home = "tomlctl/src/layout.rs"
class = "passed-over"
shipped = true
older = true

[[duplicate]]
what = "Which wrapper words are dropped before a worker's command is judged"
copies = ["claude/skills/tomlctl/references/agents.md:140", "claude/skills/tomlctl/references/plan-run.md:249"]
home = "claude/skills/tomlctl/references/agents.md"
class = "other"
shipped = false
older = true

[[duplicate]]
what = "The tomlctl test command with its root and lock timeout set, built by hand in each new json test"
copies = ["tomlctl/tests/common/mod.rs:770", "tomlctl/tests/json.rs:310", "tomlctl/tests/json.rs:376", "tomlctl/tests/json.rs:400", "tomlctl/tests/json.rs:429"]
home = "tomlctl/tests/common/mod.rs"
class = "other"
shipped = false
older = true
```

## Answer

1. **`git status` read**: keep `worktree.rs`, which reports both paths of a rename; export it through `migrate_support`, as `git_at` now is.
2. **End of a shell word**: keep the runner's `lex`, which also ends a word at an operator; let it give a word's end.
3. **Reopening a removed row's item** (docs): keep `elaborate.md`'s text, which looks for another row first; move it to `in-a-flow.md`.
4. **JSON read before a write**: one helper in `json.rs` for the live write and both dry runs; the live one is the better.
5. **Glimpse box**: one helper in `panel.rs`; `links.rs` is the better. This is open review finding F247.
6. **`paths` globs**: keep `generated.rs`; `gates_config.rs` is the last config to compile its own.
7. **`plan.toml` and `tasks.toml`**: `layout.rs`; the workers' hint holds, at ten lines of xtask.
8. **`backlog.toml`**: `layout.rs`; two literals left in `io.rs`.
9. **Wrapper words** (docs): keep `agents.md`; `plan-run.md` already links to it.
10. **Test command** (tests): keep `common::cli`.

## Findings

- **Library/API or file**: `xtask/src/migrate/classify.rs:747` `dirty_paths`
- **Source**: `tomlctl/src/plan/worktree.rs:21` and `:40`; a scratch repository with one staged rename
- **Evidence-grade**: high
- **Finding**: Two readers of `git status` disagree on a rename; use the one in `worktree.rs`.
- **Details**: For a staged `git mv old.rs new.rs`, the flags of `dirty_paths` print `R  new.rs|old.rs` and it skips the second path. `git_status` passes `--no-renames` and gets `A  new.rs|D  old.rs`. The `worktree.rs` pair is the better: it names every changed path and needs no rename case. It is `pub(super)`, so it needs an export through `migrate_support`. The fix touches those two files, `classify.rs` and possibly `tomlctl/src/plan/mod.rs`.
- **Counter**: The migration is blocked by either answer, so only the list it prints differs; a wish to keep xtask's use of tomlctl small would leave it.
- **Impact on plan / report**: small fix; the change already moved this function's git command to tomlctl.

- **Library/API or file**: `tomlctl/src/agents/audit.rs:1202` `after_shell_word`
- **Source**: `tomlctl/src/gate/runner/mod.rs:1344` `lex`; owner records O78 and O127 give the reading of a command's words to that file
- **Evidence-grade**: high for the difference, medium for its effect
- **Finding**: The quote and backslash rules that end a shell word are written in both files, and they differ at an operator.
- **Details**: `lex` ends a word at `;`, `&`, `|`, `<`, `>` and parentheses; `after_shell_word` ends it at whitespace only. By reading, `X=1;cargo build` loses `X=1;cargo` in `without_wrappers`. `lex` is the better, being the recorded owner. Its word token keeps a start but no end, so it needs an end offset first. The two already share `quoted_backslash`.
- **Counter**: `plan run report` splits at `;` before it asks, and I found no command that is judged wrongly, so the difference may never show.
- **Impact on plan / report**: moderate fix in two files; the worker for this row chose one scan over two but did not weigh `lex`.

- **Library/API or file**: `claude/skills/plan-engine/references/elaborate.md:240`
- **Source**: `claude/skills/implement-engine/references/area-cleanup.md:216`
- **Evidence-grade**: high
- **Finding**: Two pages say how to return the backlog item of a removed row, and only one checks that no other row closes it.
- **Details**: `elaborate.md` reads the row's `closes`, looks for another row that closes the item, and reopens it only when there is none. `area-cleanup.md` step 3 reopens every item, and gives no command for reading them. `elaborate.md` is the better. `area-cleanup.md` keeps what is its own: the patch paths, dropping the `cleanup` tag, and working before the removal.
- **Counter**: If each cleanup row always closes an item no other row closes, the missing check never matters there.
- **Impact on plan / report**: a docs fix in three files; `finish-reentry.md:124` also removes a row and says nothing of its item.

- **Library/API or file**: `tomlctl/src/json.rs:441` `dry_run_set`, `:448` `dry_run_unset`, `:328` `mutate_json`
- **Source**: the three functions
- **Evidence-grade**: high
- **Finding**: Verifying the sidecar and then reading the file or `{}` is written three times.
- **Details**: The two dry runs share three identical lines, and the live write has the first two. The fault this change fixes was the dry runs leaving out the check the live write made. The live write is the better, as the behaviour the others rehearse; a helper taking `file` and `integrity` serves all three.
- **Counter**: Two calls in a row may be judged too little to name.
- **Impact on plan / report**: one-file fix.

- **Library/API or file**: `glimpse/src/view/links.rs:69` `render`
- **Source**: `selector.rs:81`, `themes.rs:81`, `legend.rs:89` in the same folder
- **Evidence-grade**: high
- **Finding**: Four boxes each work out their size, centre it, clear it and draw the frame.
- **Details**: This change made the same title-width edit in three of them. `links.rs` is the better: it converts to `u16` with a limit where `selector.rs` and `themes.rs` use `as u16`. `legend.rs` adds one column and a footer, so it can share the box size only. `form.rs:165` clamps to its own limits and is no copy.
- **Counter**: F247 is open and in no `apply_picks` list, so the user has seen it and not chosen it.
- **Impact on plan / report**: four files and `panel.rs`; settle it together with F247.

- **Library/API or file**: `tomlctl/src/gates_config.rs:367`
- **Source**: `tomlctl/src/generated.rs:44` `PathGlobs::new`; `tomlctl/src/ui_capture.rs:18`; owner record O105
- **Evidence-grade**: high
- **Finding**: The gates config builds its own glob set where `PathGlobs` does it.
- **Details**: Matching agrees, since both use `path_glob`, and the error text would stay the same. `PathGlobs` is the better: it is the recorded owner and three other configs use it. The gates `parse` has no `root`, which `PathGlobs::new` takes, so either pass one or split out the compile step. The `path_globs` field, trimmed by hand at line 353, is read outside the parser only by a test.
- **Counter**: `Gate::covers` never asks about folders, so the `root` would be unused there.
- **Impact on plan / report**: small fix in two files.

- **Library/API or file**: `xtask/src/migrate/apply.rs:332` `verify` and `xtask/src/migrate/classify.rs:203` `flows`
- **Source**: `tomlctl/src/layout.rs:27` and `:29`
- **Evidence-grade**: high
- **Finding**: xtask spells the two store names by hand though `layout.rs` now declares them public.
- **Details**: Both files already import `layout` and use its `REVIEW_STORE_FILE` beside the literals. The constants are the better copy. The sidecar name at line 332 can be built from `PLAN_FILE`.
- **Counter**: A migration may want names frozen at the layout it migrates from, but these are the names of the new layout.
- **Instances**: `apply.rs` 233, 332, 334, 337, 339, 341, 348; `classify.rs` 203, 425, 441; swept with `(plan|tasks)\.toml` outside tests; complete for these two files
- **Impact on plan / report**: mechanical fix in two files.

- **Library/API or file**: `tomlctl/src/io.rs:904` `SCHEMA_SEEDED_FLOW_FILES` and `:962` `seeded_schema_version`
- **Source**: `tomlctl/src/layout.rs:65` `BACKLOG_STORE` and `:76` `store_name`
- **Evidence-grade**: high
- **Finding**: `backlog.toml` stays a literal in the list whose other three names this change moved to `layout.rs`.
- **Details**: `store_name(BACKLOG_STORE)` gives the name, but `store_name` is not `const`, so the list cannot call it as it stands. A `BACKLOG_FILE` constant in `layout.rs`, or a comparison made in the function, settles it.
- **Counter**: The name is matched with no directory, so it can be seen as a different fact from the store's path.
- **Impact on plan / report**: small fix in two files.

- **Library/API or file**: `claude/skills/tomlctl/references/plan-run.md:249`
- **Source**: `claude/skills/tomlctl/references/agents.md:140`
- **Evidence-grade**: high
- **Finding**: The list of dropped wrapper words is written out beside the link to the page that owns it.
- **Details**: The two now agree, but this change had to add `time`, `nice` and `env` to `plan-run.md`, which had fallen behind. `agents.md` is the better, being the fuller. `plan-run.md` can say "the leading words `agents audit` drops".
- **Counter**: A reader of the report page may want the list in place.
- **Impact on plan / report**: one-line docs edit.

- **Library/API or file**: `tomlctl/tests/json.rs:310`
- **Source**: `tomlctl/tests/common/mod.rs:770` `cli`
- **Evidence-grade**: high
- **Finding**: The four new tests build the command and its two variables by hand.
- **Details**: `common::cli(&root)` sets the same root and lock timeout. The refusal closure at line 309 and the loop at line 428 also run a call and read its error envelope in the same way. The shared helper is the better.
- **Counter**: The whole file is written this way, 21 times, so the new tests follow their neighbours.
- **Impact on plan / report**: tidy-up only.

Coverage: read the whole diff of the named files; `tomlctl/src/backlog/add.rs` has no change in it. No file is untracked among them. Read in part, not in full: `audit.rs`, `gate/runner/mod.rs`, `io.rs`, `generated.rs`, `gates_config.rs`, `worktree.rs`, `git_stdin.rs`, the xtask migration files, the glimpse views and the docs around each change. Checks run: the recorded owners' concerns, open duplication findings, `plan duplicates` for apply-1, searches for each repeated literal and helper, and the scratch rename; no build or test. Ruled out: which launches `--since-launch` counts, written in four places, since apply-1 dropped it with a reason and the texts still agree; the `reason=duplicates <id>: ` listing in `report.md:26` and `duplicate-check.md:205`, one command used by two steps; `last_reproduce` and `last_ok_reproduce`, which share their query; the `↑ more` window in `links.rs` and `selector.rs`, open as F248 and not touched here; glimpse's own git calls in `flows.rs:119` and `source/doc.rs:229`, outside this change; `PathGlob` in `design/mod.rs`, which needs each glob's length.
