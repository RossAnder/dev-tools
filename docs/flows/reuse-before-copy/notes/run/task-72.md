Status: done — backlog/schema.rs stamps the store, finds a row and words a missing one for every caller in this task's files; the task check still exits 1 on accept check 4 as stored, which ruling Q5 amended and which passes as amended

```toml run-note
files_touched = [
  "claude/skills/tomlctl/references/backlog-queue.md",
  "claude/skills/tomlctl/references/backlog.md",
  "tomlctl/src/backlog/add.rs",
  "tomlctl/src/backlog/edit.rs",
  "tomlctl/src/backlog/evidence.rs",
  "tomlctl/src/backlog/evidence_ops.rs",
  "tomlctl/src/backlog/focus.rs",
  "tomlctl/src/backlog/query.rs",
  "tomlctl/src/backlog/relate.rs",
  "tomlctl/src/backlog/schema.rs",
  "tomlctl/src/backlog/seen.rs",
  "tomlctl/src/backlog/triage.rs",
  "tomlctl/src/plan/open.rs",
  "tomlctl/src/tasks/backlog_refs.rs",
  "tomlctl/tests/backlog_write.rs",
]

[[deviations]]
what = "`relate::index_of` became two functions in schema.rs: `live_position`, which gives an Option, and `live_index`, which takes the verb's rule and refuses a miss"
why = "relate follows ids that may be gone and must not fail on them, and edit's `live_index` always worded the miss as edit's own rule; one function returning a Result would have made relate discard errors"
means = "replace relate::index_of with edit::live_index, moved beside missing_live_row"

[[deviations]]
what = "`query::stored_row` is deleted and its callers call `require_row`; `add::resolve_related` calls `require_row` where the detail names `find_row`"
why = "the first would have been a wrapper adding nothing, and the second refuses a miss in the same words and kind as `require_row`"
means = "keep stored_row returning the shared refusal; call find_row in resolve_related"

[[deviations]]
what = "`convert::item_str` replaces the private readers in plan/open.rs and tasks/backlog_refs.rs, where the detail names `convert::str_field`"
why = "both hold the row as a TOML value, not as a table"
means = "convert::str_field in open.rs and backlog_refs.rs"

[[provides]]
symbol = "backlog::schema::stamp_root"
path = "tomlctl/src/backlog/schema.rs"
use = "record the day the backlog store last changed"
changed = "moved from backlog/add.rs"

[[provides]]
symbol = "backlog::schema::find_row"
path = "tomlctl/src/backlog/schema.rs"
use = "find a backlog row by id, live before compacted, and say which it is"
changed = "moved from tasks/backlog_refs.rs"

[[provides]]
symbol = "backlog::schema::require_row"
path = "tomlctl/src/backlog/schema.rs"
use = "the row an id names, live or compacted, or the `not_found` refusal"
changed = ""

[[provides]]
symbol = "backlog::schema::missing_live_row"
path = "tomlctl/src/backlog/schema.rs"
use = "the words for an id with no live row, with the verb's own rule when the id is compacted"
changed = "`relate` no longer speaks of compaction for an id that never existed, and says a compacted one has been compacted"

[[provides]]
symbol = "backlog::schema::live_position, backlog::schema::live_index"
path = "tomlctl/src/backlog/schema.rs"
use = "the index of a live backlog row, as an Option or refusing a miss with the verb's rule"
changed = "live_index moved from backlog/edit.rs and now takes the rule"

[[provides]]
symbol = "add::resolve_base_sha"
path = "tomlctl/src/backlog/add.rs"
use = "the commit `backlog add` and `add-many` record for --auto-base-sha"
changed = "run from another repository it gives the store's commit, and from a linked worktree that worktree's"

[[provides]]
symbol = "backlog focus refusal of an unknown id"
path = "tomlctl/src/backlog/focus.rs"
use = "what `backlog focus` answers for an id with no live row"
changed = "an id no item ever had is `not_found`, naming the store file; a compacted one stays `validation`"

[[reuse]]
need = "find a backlog row by id"
found = "tomlctl/src/tasks/backlog_refs.rs find_row"
did = "extended"

[[reuse]]
need = "stamp the store as updated"
found = "tomlctl/src/backlog/add.rs stamp_root"
did = "extended"

[[reuse]]
need = "word a missing live row"
found = "tomlctl/src/backlog/edit.rs not_found"
did = "extended"

[[reuse]]
need = "run git quietly in a folder"
found = "tomlctl/src/git_stdin.rs git_quiet, git_at"
did = "called"

[[reuse]]
need = "read a row's text field"
found = "tomlctl/src/convert.rs item_str"
did = "called"

[[reuse]]
need = "keep the first of each repeated value"
found = "tomlctl/src/convert.rs distinct"
did = "called"

[[reuse]]
need = "a validation refusal that is its message alone"
found = "tomlctl/src/errors.rs refusal"
did = "called"

[[reuse]]
need = "whether a task row is committed"
found = "tomlctl/src/tasks/schema.rs TaskRow::is_committed"
did = "called"

[[reuse]]
need = "read the --json payload"
found = "tomlctl/src/io.rs read_json_value_from_arg"
did = "called"

[[reuse]]
need = "the git directory a repository's worktrees share"
found = "tomlctl/src/flow/active.rs main_worktree, tomlctl/src/flow/tracking.rs exclude_path, tomlctl/src/backlog/convert.rs backup_dir"
did = "copied"
why = "each reads it inside a function that answers something else, none gives the directory itself, and this task may touch none of those files"

[[tangential]]
kind = "debt"
area = "tomlctl/src/git_stdin.rs"
summary = "`git rev-parse --git-common-dir` is run and joined onto its folder in four places: `common_git_dir` in backlog/add.rs, `main_worktree` in flow/active.rs, `exclude_path` in flow/tracking.rs and `backup_dir` in backlog/convert.rs"
why = "each resolves the relative answer git gives by its own rule"
proposal = "move `common_git_dir` to git_stdin.rs and call it from the four"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 72"
result = "fail"

[[checks]]
command = "! git grep --untracked -qE 'insert\\(FIELD_LAST_UPDATED' -- tomlctl/src/backlog ':!tomlctl/src/backlog/schema.rs' ':!tomlctl/src/backlog/compact.rs' ':!tomlctl/src/backlog/reconcile.rs'"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(add_of_a_terminal_or_unknown_row_is_refused) + test(auto_base_sha_in_a_linked_worktree)'"
result = "pass"
```

## The task check

Its last call passed 19 of 20 checks. The one that failed is accept check 4, that the store is stamped by `stamp_root` alone. It searches all of `tomlctl/src/backlog`, and `reconcile.rs` still inserts the date by hand. That file belongs to task 93, which waits on this one.

Request Q5 asked for the check to be corrected, and the orchestrator granted it: this row keeps the check with `compact.rs` and `reconcile.rs` excluded, and row 93 gets the check as it stands. The stored check is changed at the drain, so the task check still ran the old one. Run by hand as amended, it passes.

## What changed

- `backlog/schema.rs`: holds `stamp_root`, `find_row`, `require_row`, `missing_live_row`, `live_position` and `live_index`. The store's path comes from `layout::BACKLOG_STORE`.
- `backlog/add.rs`: `--auto-base-sha` asks git in the current folder when that shares the store's git directory, and at the store's root otherwise. The `--json` payload is read by `read_json_value_from_arg`, so an error reading the file or stdin is now led by "parsing --json" too.
- `backlog/edit.rs`, `seen.rs`, `triage.rs`, `focus.rs`, `relate.rs`: stamp, find and refuse through schema.rs. A store whose root is no table is now refused by each of them rather than left unstamped.
- `backlog/evidence.rs`, `evidence_ops.rs`, `query.rs`: find rows through schema.rs. `git check-ignore` is started by `git_at`, so variables a git hook exports no longer change its answer.
- `plan/open.rs`, `tasks/backlog_refs.rs`: call the shared lookup, `item_str`, `CONTEXT_FILE` and `is_committed`. `plan/open.rs` holds no status word and neither reads nor writes a flow's status, so F327 left nothing to change there.
- `backlog.md`, `backlog-queue.md`: say which commit `--auto-base-sha` records, and which kind `backlog focus` gives an unknown and a compacted id.
- `tests/backlog_write.rs`: the three tests the accept checks name. The unit test in `focus.rs` expects `not_found` for an unknown id.

`stamp_root` and `find_row` stay as they were in behaviour. `compact.rs` and `reconcile.rs` keep their own stamps for task 93.
