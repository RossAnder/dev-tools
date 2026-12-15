Status: done — the check, search, cluster, evidence audit, plan open, inputs store and capabilities read the new backlog rows

```toml run-note
files_touched = [
    "tomlctl/src/backlog/check.rs",
    "tomlctl/src/backlog/query.rs",
    "tomlctl/src/backlog/cluster.rs",
    "tomlctl/src/backlog/evidence.rs",
    "tomlctl/src/backlog/evidence_ops.rs",
    "tomlctl/src/backlog/normalise.rs",
    "tomlctl/src/backlog/schema.rs",
    "tomlctl/src/backlog/ids.rs",
    "tomlctl/src/inputs.rs",
    "tomlctl/src/plan/open.rs",
    "tomlctl/src/output/template.rs",
    "tomlctl/src/capabilities.rs",
    "tomlctl/src/convert.rs",
    "tomlctl/tests/backlog_read.rs",
    "tomlctl/tests/backlog_check_batch.rs",
    "tomlctl/tests/list_grep.rs",
    "tomlctl/tests/plan_open.rs",
]

[[deviations]]
what = "`backlog check` prints `fingerprint` and, on a candidate, `problem`, where it printed `dedup_id` and `context`; the `dedup_id` reason is now `fingerprint`"
why = "It matches what `backlog add` already prints, and the window section keeps old names for input only. Keeping the old output names was the alternative; they would name nothing on the row."

[[deviations]]
what = "`list --kind` with an old name that became a kind and a tag selects on both"
why = "`flaky-test` read as `defect` alone would list every defect. Capture and conversion both store the tag. An unknown name selects the way a capture under it is stored: unsorted, with that tag."

[[deviations]]
what = "The evidence audit and plan open read a four-name constant, `DETAIL_FIELDS` in schema.rs, not the field table"
why = "The table cannot single out the four: its searched and scanned flags also cover the summary and the decision reasons. Scanning those for file names would report files missing that nobody cited."
means = "the design's one field table"

[[deviations]]
what = "`backlog cluster` reads no prose; only its kind vocabulary changed"
why = "It groups by area, tags and relations and never read `context`, so the detail misdescribes it."

[[deviations]]
what = "`KINDS`, `FIELD_CONTEXT`, `FIELD_DEDUP_ID` and the test-only `TERMINAL_DATE_FIELDS` stay in schema.rs"
why = "add.rs and edit.rs use the first three to accept the old spellings through the window, and triage.rs's tests use the last. The inputs store has its own list, since it keeps the old names for good."

[[deviations]]
what = "`backlog list --status` now publishes `parked` among its values in capabilities"
why = "The constant that left it out was one of those kept for this module, and the status is valid on a row."

[[deviations]]
what = "Two rows sharing an id collide only when their birth fingerprints differ"
why = "It keeps the present rule, under which two copies of one item are not a collision, now that a copy may also have gained a later wording."

[[tangential]]
kind = "debt"
area = "claude/skills/tomlctl/references/backlog-recipes.md"
summary = "The `backlog get` recipe's template names `{context}`, which no row has any more"
why = "It prints nothing there and now warns of an unmatched path; output-options.md also still lists `dedup_id` in the `backlog check` header"

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 30"
result = "pass"

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml --all-targets"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast -E 'test(/^(backlog|inputs|plan::open|output|capabilities|convert|ledgers)::/) | test(/^(backlog_.*|list_grep|list_limited|plan_open|plan_lifecycle|plan_approve|inputs|capabilities|output_options|library_facade|payload_toml|layout_stamp)::/)'"
result = "pass"
```

## What changed

- `check.rs`: a probe matches a row by any fingerprint the row holds. `--kind` decides no verdict now, so the parameter is accepted and unused, and a batch line's `kind` is checked for its type only. The similarity rungs are unchanged.
- `query.rs`: the default `--grep` fields are the live, searched ones of the field table. `--grep-field context` reads `problem`.
- `cluster.rs`: a kind outside the vocabulary is shown as `unsorted`.
- `evidence.rs`: cited file names are collected from the four prose fields and `evidence`.
- `plan/open.rs`: Background gives each filled field its own labelled paragraph (`Problem:`, `Proposal:`, `Value:`, `Settled by:`).
- `inputs.rs`: `capture_kind` takes the five current kinds and the four older names, stored as written.
- `output/template.rs`: the new prose and sorting fields replace `context` among the optional fields.
- `capabilities.rs`: lists the new kinds.
- `schema.rs`, `ids.rs`: the old-vocabulary coercion, the compacted-field list, the status list without `parked` and the kind-covering fingerprint are gone.
- `convert.rs` (the crate's own, not the backlog's): `str_field_json` lost its last caller and is deleted.

`list_limited.rs`, `plan_lifecycle.rs`, `plan_approve.rs` and `tests/inputs.rs` needed no edit: their old-format fixtures are converted on read and pass.

## Request

Q1 asked for `tomlctl/src/convert.rs`, to delete `str_field_json`: granted, for the helper, its comment and its module-header line only.

## Checks

The last test run passed 811 of 811, including the 15 tests that failed until these modules switched over. The clippy run was made before `str_field_json` was deleted and warned of it; the task check's later lint passed. It also gave two style warnings in `tomlctl/tests/backlog_edit.rs`, which another task holds.
