Status: done — the migration finds uncommitted paths through `migrate_support::uncommitted_paths` and takes its plan and task store names from `layout`

```toml run-note
files_touched = [
  "tomlctl/src/migrate_support.rs",
  "tomlctl/src/plan/mod.rs",
  "tomlctl/src/plan/worktree.rs",
  "xtask/src/migrate/apply.rs",
  "xtask/src/migrate/classify.rs",
]

[[provides]]
symbol = "migrate_support::uncommitted_paths"
path = "tomlctl/src/migrate_support.rs"
use = "the changed and untracked paths of a repository under some pathspecs, sorted, for code outside the crate"
changed = "it replaces the git_at re-export; the migration now lists a staged rename by both its old and its new path, and git failing to start reads `git status: <error>` where it read `cannot run git: <error>`"

[[provides]]
symbol = "plan::worktree::git_status, parse_status"
path = "tomlctl/src/plan/worktree.rs"
use = "the one read of git status and its set of paths, now visible to the whole crate"
changed = ""

[[reuse]]
need = "read which paths git reports as changed"
found = "tomlctl/src/plan/worktree.rs git_status and parse_status"
did = "extended"

[[reuse]]
need = "the names of the plan and task stores"
found = "tomlctl/src/layout.rs PLAN_FILE and TASKS_FILE"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 145"
result = "pass"
```

## What changed

- `tomlctl/src/plan/worktree.rs` and `tomlctl/src/plan/mod.rs`: `git_status`, `parse_status` and the
  module are visible in the crate. Their behaviour is unchanged, so the plan verbs see nothing new.
- `tomlctl/src/migrate_support.rs`: `uncommitted_paths` wraps the pair. The `git_at` re-export had no
  other user and is gone.
- `xtask/src/migrate/classify.rs`: `dirty_paths` is deleted. Its one caller still puts `:(literal)`
  before each path and still reports a failed read as `Blocker::Git` with git's own error. The store
  names come from `layout`.
- `xtask/src/migrate/apply.rs`: the store names come from `layout`, the plan store's sidecar name
  included. No path changes.

Three tests are new in `classify.rs`: a staged rename lists both its paths, a corrupt index blocks
with git's own error, and a touched path holding `[ab]` does not match its neighbours. The rename
case was not run against the old code; that it listed the new path alone is from reading it.

The migration's text for git that does not start changes only in its opening words. Neither text is
matched anywhere in the crate.
