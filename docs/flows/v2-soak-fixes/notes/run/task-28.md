Status: done — a workspace node_modules is rebuilt in the base tree with workspace links repointed into it

```toml run-note
files_touched = ["tomlctl/src/gate/base.rs", "tomlctl/tests/gate_base.rs"]

[[deviations]]
what = "A link counts as a workspace link only when it resolves inside the main tree and its target path has no `node_modules` component; a link into a package store (bun `.bun`, pnpm `.pnpm`) is linked from the main tree as before"
why = "Repointing a store link into the base tree would make it depend on the base's own node_modules being relinked; the action names workspace packages, which never live under node_modules"
means = "action: entries that are links resolving inside the main worktree point to the same path in the base tree"

[[deviations]]
what = "A regular file directly in a relinked node_modules (or @scope) is copied, not linked"
why = "A Windows junction cannot target a file and a file symlink needs privilege; lockfile-style files are small"
means = "action: link each entry from the main tree"

[[deviations]]
what = "A node_modules is relinked entry by entry only when it holds at least one workspace link (top level or one level into an @scope); otherwise it keeps its whole-directory link"
why = "Constraint: a non-workspace node_modules keeps its whole-directory link"
means = ""

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 28"
result = "pass"
```

## What changed

`tomlctl/src/gate/base.rs`: `provision`'s link step (used for `--link` paths and for overlaid ignored directories) now checks a path whose last segment is `node_modules` with `has_workspace_links`. When the main tree's directory there links a workspace package, a `Relinker` makes a real directory in the base tree and fills it: a workspace link becomes a link to the same path in the base tree, a real `@scope` directory at the top level is made real and filled the same way one level down, a file is copied, and any other entry is linked from the main tree. In a reused default tree the real `node_modules`, the real `@scope` directories and the copied files an earlier relink left are accepted and filled again in place (the reuse step already removes every link first); anything else already at an entry's path is refused with the existing `--fresh` hint. The refusal message moved into `occupied`, shared by both paths. Output JSON is unchanged.

`tomlctl/tests/gate_base.rs`: `workspace_links_resolve_into_the_base_tree_and_registry_packages_into_the_main_tree` builds a bun-style workspace with a scoped workspace link (`@ws/plugin`), an unscoped one (`app`), a registry package, a scoped registry package, a lockfile file, and a `packages/app/node_modules` overlaid through `--overlay packages`. It adds a default base tree, asserts the workspace links resolve into the base tree (reading the committed content, not the main tree's uncommitted edit) and the registry packages into the main tree, then commits a change and runs the add again on the reused tree, asserting the same with the new content, then removes the tree and checks the main tree is intact. The existing `add_links_copies_and_reports_missing_paths` still asserts a non-workspace node_modules links whole.

The first two task-check calls failed only on sibling files (`tomlctl/src/gate/run_list.rs`, `tomlctl/src/gate/run_dir.rs`, `tomlctl/src/plan/gate/run_dir.rs`, in-flight edits of other tasks); clippy and the accept test passed on the second call, and the third call passed whole.
