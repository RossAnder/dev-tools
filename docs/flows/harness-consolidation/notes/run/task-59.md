Status: done — the review code drops the markdown plan finding fields and v1_category; one plan finding form remains

```toml run-note
files_touched = [
  "tomlctl/src/review/catalogue.rs",
  "tomlctl/src/review/store.rs",
  "tomlctl/src/review/add.rs",
  "tomlctl/src/review/cells/append.rs",
  "tomlctl/src/review/fields.rs",
  "tomlctl/src/review/digest.rs",
  "tomlctl/src/review/triage.rs",
  "tomlctl/tests/review_add.rs",
  "tomlctl/tests/review_plan_records.rs",
  "tomlctl/tests/review_digest.rs",
  "tomlctl/tests/review_survey.rs",
  "tomlctl/tests/review_harness.rs",
  "tomlctl/tests/review_finish.rs",
  "tomlctl/tests/review_runs.rs",
  "tomlctl/tests/review_cover.rs",
  "tomlctl/tests/review_query.rs",
  "tomlctl/tests/review_settle.rs",
  "tomlctl/tests/flow_tracking_e2e.rs",
  "tomlctl/tests/output_options.rs",
  "tomlctl/tests/review_cells.rs",
]

[[deviations]]
what = "text_refusals lost its family parameter, so triage.rs's one call was edited under granted request Q8"
why = "with the anchor_old check gone the parameter was unused; keeping it as `_family` would have left a dead argument"
means = "files list"

[[deviations]]
what = "section_bodies (the CRLF-normalising wrapper over section_spans) was removed, its tests now use a test-local helper over section_spans, and the CRLF wrapper test was dropped"
why = "check_anchor_old was its only non-test caller; target.rs uses section_spans on text it has already normalised"
means = ""

[[deviations]]
what = "the [[cells.bound]] store fixtures holding v1_category in review_query.rs and output_options.rs were left in place"
why = "they show that a store holding v1_category still opens, which a constraint requires; only lens frontmatter fixtures lost the key, since the catalogue now refuses it"
means = ""

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 59"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- review::"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^(review_cover|review_query|review_finish|review_runs|flow_tracking_e2e)::/)'"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^output_options::/)'"
result = "fail"
```

## What changed

- `catalogue.rs`: `v1_category` is out of `LENS_KEYS`, so a lens that declares it is refused as an unknown key. Also removed: the `Entry.v1_category` field, `v1_category_for`, the `Front::v1_category` parser, the `LedgerKind` validation and its import, and `CatalogueError::BadV1Category`. `binding()` no longer takes the family it only needed for the category. The fixtures and assertions were updated to match.
- `store.rs`: `Binding.v1_category` is gone. `binding_from_toml` reads named keys only, so a store holding `v1_category` in `[[cells.bound]]` still opens, and the key is dropped on the next write. The round-trip fixture lost the key.
- `cells/append.rs`: the `bound` JSON no longer emits `v1_category`.
- `fields.rs`: removed the `plan_section`, `anchor_old` and `anchor_new` catalogue fields and their matrix rows. A row carrying any of them is now refused as "is not a field of a finding".
- `add.rs`: removed `MARKDOWN_PLAN_FIELDS`, the `plan_section` requirement, `check_anchor_old` and `section_bodies`. Outside flow mode, a defect or cleanup row now needs only `line`, which matches `review.md`. `text_refusals` checks only a cleanup's `old`. Unit tests updated.
- `digest.rs`: the report no longer shows a `§ section` location or the Anchor and Replacement details.
- `triage.rs` (granted request Q8, ruling `granted`): its one `text_refusals` call no longer passes the family.
- Tests: `v1_category` was removed from the lens frontmatter fixtures. The anchor-uniqueness integration test was dropped. The plan-cleanup and flow-less requiredness tests now use the single form, and the flow-mode test lost its `plan_section` case.

## Checks not mine

`output_options::` fails in the fixture setup on `flow init` and `flow stale` ("unrecognized subcommand"). Other milestone D cuts removed those verbs, and task 63 rewrites that file's cases. None of the failures reaches the lens fixture this task edited. The task check passed 23 of 23.
