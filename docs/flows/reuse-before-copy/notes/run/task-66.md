Status: done — layout.rs, flow/schema.rs and integrity.rs hold the names, and the migration checks and backs up every repository-level store; the task check still exits 1 on two accept checks that ruling Q2 moved to tasks 75 and 77

```toml run-note
files_touched = [
  "tomlctl/src/agents/record.rs",
  "tomlctl/src/flow/active.rs",
  "tomlctl/src/flow/doctor.rs",
  "tomlctl/src/flow/init.rs",
  "tomlctl/src/flow/list.rs",
  "tomlctl/src/flow/mod.rs",
  "tomlctl/src/flow/resolve.rs",
  "tomlctl/src/flow/schema.rs",
  "tomlctl/src/integrity.rs",
  "tomlctl/src/layout.rs",
  "tomlctl/src/lib.rs",
  "tomlctl/src/migrate_support.rs",
  "xtask/src/migrate/apply.rs",
  "xtask/src/migrate/classify.rs",
]

[[provides]]
symbol = "layout::flows_dir, layout::flow_dir"
path = "tomlctl/src/layout.rs"
use = "the folder of all flows' stores, and of one flow's, under a root; the slug is joined unchecked"
changed = ""

[[provides]]
symbol = "layout::docs_flows_dir, layout::flow_docs_dir"
path = "tomlctl/src/layout.rs"
use = "the folder of all flows' documents, and of one flow's, under a root; the slug is joined unchecked"
changed = ""

[[provides]]
symbol = "layout::FLOWS_DIR, layout::DOCS_FLOWS_DIR, layout::CONTEXT_FILE"
path = "tomlctl/src/layout.rs"
use = "the repo-relative parents of a flow's folders, and the name of its context file"
changed = ""

[[provides]]
symbol = "layout::REPO_STORES, layout::store_name"
path = "tomlctl/src/layout.rs"
use = "every single-file store under .claude, and a store's or the flows folder's name there"
changed = "both are now pub"

[[provides]]
symbol = "flow::schema::STATUS_DRAFT, STATUS_IN_PROGRESS, STATUS_COMPLETE"
path = "tomlctl/src/flow/schema.rs"
use = "a flow's status words"
changed = ""

[[provides]]
symbol = "flow::schema::status_of"
path = "tomlctl/src/flow/schema.rs"
use = "read the status of a context.toml, empty text when the key is absent"
changed = ""

[[provides]]
symbol = "flow::schema::set_status"
path = "tomlctl/src/flow/schema.rs"
use = "write a flow's status and updated date, with other keys of the root table in the same write"
changed = ""

[[provides]]
symbol = "integrity::SIDECAR_SUFFIX"
path = "tomlctl/src/integrity.rs"
use = "the suffix that names a store's sidecar"
changed = ""

[[reuse]]
need = "name the registry file"
found = "tomlctl/src/layout.rs REGISTRY_STORE"
did = "called"

[[reuse]]
need = "list the repo-level stores in the migration"
found = "tomlctl/src/layout.rs REPO_STORES"
did = "extended"

[[reuse]]
need = "read and write a flow's status"
found = "tomlctl/src/plan/approve.rs context_status and activate, tomlctl/src/plan/close.rs context_status and complete"
did = "copied"
why = "task 75 holds both files and deletes those copies"

[[reuse]]
need = "the folders of a flow"
found = ""
did = "new"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 66"
result = "fail"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --lib -E 'test(/^(flow|layout|migrate_support|agents::record|integrity)::/)'"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path xtask/Cargo.toml -E 'test(/migrate::(apply|classify)::/)'"
result = "pass"

[[checks]]
command = "cargo doc --manifest-path tomlctl/Cargo.toml --lib --no-deps --document-private-items"
result = "pass"
```

## The task check

19 of its 21 checks pass, format, clippy and both new migration tests among them. It exits 1 on the other two:

- "the sidecar suffix is declared once" finds the constants in `plan/claims.rs`, `plan/holders.rs` and `plan/lane.rs`.
- "no module declares a flow's status words itself" finds those in `plan/approve.rs`, `plan/close.rs` and `plan/commit_paths.rs`.

Tasks 75 and 77 hold those files. Request Q2 asked to move the checks there, and both changes were granted: the first goes to task 77, the second to task 75. The orchestrator edits the rows at the drain, so the stored row still listed both when the check was last run, after the ruling. `done` is by the amended spec.

## What changed

- `layout.rs`: the folder constants and functions and `CONTEXT_FILE`; `REPO_STORES` and `store_name` are pub. Its own stamp and flow-data checks use them.
- `integrity.rs`: `SIDECAR_SUFFIX`, used by `sidecar_path` and `layout::flow_data_root`.
- `flow/schema.rs`: the status words, `status_of` and `set_status`, with a test. `flow/mod.rs` makes the module `pub(crate)`.
- `flow/active.rs`, `doctor.rs`, `init.rs`, `list.rs`, `resolve.rs`, `agents/record.rs`, `lib.rs`, `migrate_support.rs`: shipped code takes the folder, file and status names from those homes. Slug checks stay where they were, and tests keep their literals.
- `xtask/src/migrate/classify.rs` and `apply.rs`: the three lists are gone. A stale `owners.toml` sidecar now blocks the migration, the closing verification covers that file, and the backup holds it with its sidecar. Each of the first and last has a test.

## For later tasks

- `STATUS_IN_PROGRESS`, `status_of` and `set_status` have no shipped caller yet and carry `#[allow(dead_code)]`. Task 75 holds `flow/schema.rs` and brings the callers, so it should delete the three attributes.
- `flow/tracking.rs` `patterns` still spells out `/.claude/flows/` and `/docs/flows/`. Task 68 holds that file.
- On Windows a path built from these functions prints with `/` inside the `.claude/flows` part, as the other `layout.rs` store paths already do. The path itself is the same.
