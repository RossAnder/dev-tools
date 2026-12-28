Status: done — stdin payloads drop a BOM and report blank input as empty; a flow's file names live in layout.rs

```toml run-note
files_touched = ["tomlctl/src/io.rs", "tomlctl/src/layout.rs", "tomlctl/src/lib.rs", "tomlctl/src/store_guard.rs", "tomlctl/src/agents/schema.rs", "tomlctl/src/flow/doctor.rs", "tomlctl/src/flow/init.rs", "tomlctl/src/plan/approve.rs", "tomlctl/src/plan/authored.rs", "tomlctl/src/plan/progress.rs", "tomlctl/src/plan/store.rs", "tomlctl/src/review/cells/propose.rs", "tomlctl/src/review/cover.rs", "tomlctl/src/review/runs.rs", "tomlctl/src/review/target.rs", "tomlctl/src/tasks/remove.rs", "tomlctl/src/tasks/snapshot.rs", "tomlctl/src/tasks/store.rs", "glimpse/src/source/scan.rs", "xtask/src/migrate_transcripts.rs", "xtask/src/migrate/discover.rs", "xtask/src/migrate/rewrite.rs"]

[[deviations]]
what = "`agents::schema::STORE_FILE` and `plan::store::BRIEF_FILE` are now re-exports of the layout names, not removed names"
why = "about ten files outside this task import them; a re-export leaves one definition, as `plan/store.rs` and `review/store.rs` already do for the review store's name"
means = "delete the constants and take the layout ones"

[[deviations]]
what = "the BOM is looked for in the first three bytes read, before the blank check, and not in the first buffered chunk after it"
why = "a pipe may split the three bytes over reads, and a BOM followed only by a newline is still an empty payload"
means = "consume the BOM when `initial` starts with it, after the empty check"

[[deviations]]
what = "only JSON's four whitespace bytes are skipped, not all ASCII whitespace"
why = "ASCII whitespace adds the form feed, which serde_json refuses from a file, so skipping it would make stdin accept what `@<path>` refuses"
means = "treat ASCII whitespace as empty"

[[provides]]
symbol = "layout::TASKS_FILE, PLAN_FILE, AGENTS_FILE, BRIEF_FILE"
path = "tomlctl/src/layout.rs"
use = "the names of a flow's task store, plan store, agent records and brief"
changed = ""

[[provides]]
symbol = "io::read_json_value_from_arg"
path = "tomlctl/src/io.rs"
use = "read a JSON value from a flag, a file or stdin"
changed = "from stdin, one leading BOM is dropped, and input holding only whitespace is reported as `stdin was empty`"

[[provides]]
symbol = "io::read_json_arg, io::read_text_arg, io::read_ndjson_source"
path = "tomlctl/src/io.rs"
use = "read text, JSON text or NDJSON from a flag or stdin"
changed = "from stdin, one leading BOM is dropped, so a BOM alone counts as empty"

[[reuse]]
need = "drop a leading BOM from stdin"
found = "tomlctl/src/io.rs strip_bom"
did = "called"

[[reuse]]
need = "report blank stdin as empty in the streaming JSON reader"
found = "tomlctl/src/io.rs parse_json_capped"
did = "extended"

[[reuse]]
need = "one home for a flow's file names"
found = "tomlctl/src/layout.rs CONTEXT_FILE"
did = "extended"

[[reuse]]
need = "the flows directory and a flow's relative path in xtask and glimpse"
found = "tomlctl/src/layout.rs flows_dir, flow_rel"
did = "called"

[[tangential]]
kind = "debt"
area = "xtask/src/migrate"
summary = "classify.rs (the flow listing and the two store paths it reads) and apply.rs (the task-store path and the sidecar steps) still spell `plan.toml` and `tasks.toml` as literals"
why = "layout.rs now exports PLAN_FILE and TASKS_FILE; both files were held by another running task"
proposal = "use the layout names there"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 116"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --lib -E 'test(/io::tests::(parse_json_capped|read_capped|read_json|read_text|seed_doc)/) + test(/review::target::/)'"
result = "pass"
```

## What changed

- `tomlctl/src/io.rs`: `parse_json_capped` drops one leading BOM, then skips leading whitespace. Input holding
  nothing else gets the `stdin was empty` message, or the overflow message when it is past the cap. The skipped
  whitespace is stood in for by padding, so serde's error still names the line and column of the piped text.
  `read_capped_to_string` applies `strip_bom`. Two comments were corrected: which parser refuses a BOM, and where
  `item_id_json` is used. New tests cover blank input, a BOM read whole and one byte at a time, two BOMs, and the
  reported position.
- `tomlctl/src/layout.rs`: declares the four names. `SNAPSHOT_INPUTS` in `lib.rs` is built from three of them in its
  old order, and the other tomlctl files take the names from there. No name or path changes.
- `glimpse/src/source/scan.rs`, `xtask/src/migrate_transcripts.rs`, `xtask/src/migrate/discover.rs` and
  `xtask/src/migrate/rewrite.rs`: use the layout names and path helpers.
- `tomlctl/src/backlog/add.rs`: unchanged, since the shared reader carries the fix for it.

## Request

Q12 asked for `tomlctl/src/review/target.rs`, whose `RecordTarget::file` spelled three of the names: granted, and
moved to the layout names.

## Tried on a built binary

A debug build of the `tomlctl` crate was run in throwaway repositories. `echo | tomlctl backlog add --json -` answers
`stdin was empty`. A BOM-led object on `json set --json -` is accepted. A BOM-led line on
`backlog add-many --ndjson -` is parsed and refused only for its missing `summary`. The findings' reproduce check is
the gate's and was not run here. The tests of glimpse and xtask were not run either; both crates passed the workspace
clippy step inside the task check.
