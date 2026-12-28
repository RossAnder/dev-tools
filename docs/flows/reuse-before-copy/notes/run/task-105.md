Status: done — the review and the migration take a flow's folders from layout.rs and FlowPaths

```toml run-note
files_touched = [
  "tomlctl/src/layout.rs",
  "tomlctl/src/review/cover.rs",
  "tomlctl/src/review/target.rs",
  "tomlctl/src/review/tier.rs",
  "xtask/src/migrate/apply.rs",
  "xtask/src/migrate/classify.rs",
]

[[provides]]
symbol = "layout::flow_rel"
path = "tomlctl/src/layout.rs"
use = "a flow's store directory as repo-relative text, with no trailing slash, for code outside the crate that cannot reach FlowPaths"
changed = ""

[[reuse]]
need = "a flow's store and document folders as repo-relative text, in the review"
found = "tomlctl/src/plan/claims.rs FlowPaths"
did = "called"

[[reuse]]
need = "a flow's store folder as repo-relative text, in the migration"
found = ""
did = "new"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 105"
result = "pass"
```

## What changed

- `tomlctl/src/layout.rs`: added `flow_rel`, since both migration files build `.claude/flows/<slug>` several times and `FlowPaths` is private to tomlctl.
- `tomlctl/src/review/cover.rs`, `target.rs`, `tier.rs`: flow record and document paths come from `FlowPaths`.
- `xtask/src/migrate/apply.rs`, `classify.rs`: present flow folder names come from `flow_rel`, `FLOWS_DIR`, `flows_dir`, `store_name` and `CONTEXT_FILE`. Old-layout names stay literal, as do tests.

No user sees anything changed: every path built, stored or printed is the same text.

One process departure: the source edits were applied by a short Python script run from the session scratchpad, not with the Edit tool. It matched each old text an exact number of times and kept line endings.
