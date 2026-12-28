Status: done — the migration finds every repository tomlctl refuses, and the store names, the scope review folder and the date key are each spelled once

```toml run-note
files_touched = [
    "CLAUDE.md",
    "tomlctl/src/agents/schema.rs",
    "tomlctl/src/flow/tracking.rs",
    "tomlctl/src/io.rs",
    "tomlctl/src/layout.rs",
    "tomlctl/src/migrate_support.rs",
    "tomlctl/src/plan/emit.rs",
    "tomlctl/src/plan/lane.rs",
    "tomlctl/src/plan/schema.rs",
    "tomlctl/src/review/stats.rs",
    "tomlctl/src/review/store.rs",
    "tomlctl/src/tasks/schema.rs",
    "xtask/src/migrate/apply.rs",
    "xtask/src/migrate/classify.rs",
    "xtask/src/migrate/discard.rs",
    "xtask/src/migrate/discover.rs",
    "xtask/src/migrate/mod.rs",
    "xtask/src/migrate/report.rs",
    "xtask/src/migrate/rewrite.rs",
]

[[provides]]
symbol = "layout::review_scope_rel"
path = "tomlctl/src/layout.rs"
use = "the folder of flow-less review stores, repo-relative with no trailing slash"
changed = ""

[[provides]]
symbol = "layout::review_scope_dir"
path = "tomlctl/src/layout.rs"
use = "the folder of flow-less review stores under a repository root"
changed = ""

[[provides]]
symbol = "layout::holds_flow_data"
path = "tomlctl/src/layout.rs"
use = "whether a repository holds any flow data on disk"
changed = "public, with the same answer"

[[provides]]
symbol = "layout::INPUTS_STORE, layout::REGISTRY_STORE"
path = "tomlctl/src/layout.rs"
use = "the repo-relative paths of the input store and the flow registry"
changed = "public, with the same values"

[[provides]]
symbol = "migrate::SETTINGS"
path = "xtask/src/migrate/mod.rs"
use = "the repo-relative path of the project's settings file, for the migration"
changed = "moved from apply.rs and visible to every migration module"

[[reuse]]
need = "whether a repository holds flow data"
found = "tomlctl/src/layout.rs holds_flow_data"
did = "extended"

[[reuse]]
need = "the name of the stores' date key"
found = "tomlctl/src/io.rs LAST_UPDATED"
did = "called"

[[reuse]]
need = "the repo-level store paths in the migration"
found = "tomlctl/src/layout.rs REGISTRY_STORE and INPUTS_STORE"
did = "extended"

[[reuse]]
need = "the names of a flow's tasks and plan stores"
found = "tomlctl/src/layout.rs TASKS_FILE and PLAN_FILE"
did = "called"

[[reuse]]
need = "the folder of flow-less review stores"
found = ""
did = "new"

[[tangential]]
kind = "debt"
area = ".claude/gates.toml"
summary = "The task check compiles no xtask test code: its clippy form is `cargo clippy --workspace --locked`, without --all-targets, and no files form runs xtask's tests"
why = "The task check exited 0 while a test in xtask/src/migrate/apply.rs did not compile, so such a break is not seen before the milestone's gate"
proposal = "Declare a files form running the xtask tests for xtask/**/*.rs, or add --all-targets to the clippy form"

[[tangential]]
kind = "defect"
area = "tomlctl/src/plan"
summary = "The task check called a compile failure `fail` instead of `noise` when every error was in a sibling's file, because rustc's `note: similarly named function` line pointed into a file the task holds"
why = "A worker is told that a neighbour's half-finished edit is its own failure"
proposal = "Take a rustc diagnostic's paths from its `error` location only, not from its notes"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 209"
result = "pass"

[[checks]]
command = "cargo test --manifest-path xtask/Cargo.toml -- migrate::"
result = "pass"

[[checks]]
command = "cargo test --manifest-path xtask/Cargo.toml --test migrate"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- review::store layout:: migrate_support plan::lane"
result = "pass"
```

## What changed

**Discovery (`xtask/src/migrate/discover.rs`).** A work tree is now flow-using when `layout::holds_flow_data` says so, when `.claude/flows/` is there even if empty, or when the old scope review folder is there. A repository holding only `.claude/backlog.toml`, another repo-level store or a scope review store is therefore found, and `--apply` stamps it. One test in `discover.rs` covers finding a repository with only a backlog and one with only a scope store. One in `apply.rs` takes a backlog-only repository from refused to stamped and accepted. Linked worktrees holding only such a store are now listed as skipped too. `CLAUDE.md` says what the command finds, by pointing at its **Flow data layout** section, so the closing "See" sentence there went.

**`tomlctl/src/layout.rs`.** Added `review_scope_rel` and `review_scope_dir`; made `holds_flow_data`, `INPUTS_STORE` and `REGISTRY_STORE` public. Present users see no change. The two new functions are used in `migrate_support.rs`, `review/store.rs`, `review/stats.rs`, `plan/emit.rs`, `flow/tracking.rs` and the migration's `apply.rs`, `classify.rs` and `rewrite.rs`.

**`tomlctl/src/io.rs` and the schemas.** The seed, the lane check and the four store schemas use `LAST_UPDATED`. Users of `io.rs` see no change, and the stored key is the same.

**Migration names.** The registry and input store paths come from `layout.rs`, and `SETTINGS` lives in `migrate/mod.rs`. The messages print the same text as before.

**`tomlctl/src/migrate_support.rs`.** The tasks and plan store paths use `TASKS_FILE` and `PLAN_FILE` instead of positions in `SNAPSHOT_INPUTS`.

**`tomlctl/src/plan/schema.rs`.** The docs of `base_checked` and `base` give the current base-rerun rules.

## Checks

The task check passed first, then a hand run of the xtask tests showed a missing borrow in a test in `apply.rs`, which was fixed. The next task check failed only on siblings' unfinished edits in `tomlctl/src/agents/audit.rs` and `tomlctl/src/items/mod.rs`. Once those compiled, the last call exited 0 with 20 checks passed. The accept check on reproductions is the gate's and was not run here.
