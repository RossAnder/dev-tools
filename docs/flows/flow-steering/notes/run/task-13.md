Status: done — flow-bound runs store their stamps, and `--flow-bounds --unreviewed` measures only what no finished run of the family covers

```toml run-note
files_touched = [
  "tomlctl/src/review/bounds.rs",
  "tomlctl/src/review/runs.rs",
  "tomlctl/src/review/fields.rs",
  "tomlctl/src/review/mod.rs",
  "tomlctl/tests/review_runs.rs",
]

[[deviations]]
what = "A finished run whose recorded base or head no longer names a commit is listed under uncounted_runs, like one with no head"
why = "The design names only the missing head. After a rebase the range cannot be told either; failing the start would block the review, and silence would hide that the run was not counted"
means = ""

[[deviations]]
what = "A covered stamp is never read as a follow-up commit of an unreviewed run"
why = "When the unreviewed stamp is older than a covered one touching the same file, the follow-up rule would otherwise carry head to HEAD and measure the reviewed commit again"
means = ""

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 13"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^review_runs::flow_bounds_/) + test(/^review::bounds::tests::/)'"
result = "pass"
```

## What changed

- `tomlctl/src/review/bounds.rs`: adds `coverage(root, store, family, stamps)`, which returns the covered stamps, spelled as the task rows hold them, and `uncounted_runs`. `compute` takes the covered set, works on the rest and refuses when none is left.
- `tomlctl/src/review/runs.rs`: adds `--unreviewed`, which requires `--flow-bounds`. Every `--flow-bounds` start stores `stamps` on the run; with `--unreviewed` the output also carries `uncounted_runs`. A flow with no review store yet counts as having no coverage. Plain `--flow-bounds` still measures every stamp.
- `tomlctl/src/review/fields.rs`: adds the computed run field `stamps`.
- `tomlctl/src/review/mod.rs`: `bounds` is `pub(crate)`, so `plan checkpoint` can call `bounds::flow_stamps` and `bounds::coverage` and look up each row's `commit` in `covered`. `flow_stamps` refuses a flow with no task store.
- `tomlctl/tests/review_runs.rs`: the four accept tests, the stored `stamps` asserted in the existing flow-bounds test, and `stamp_flow` widened to any number of rows.

## Checks

The task check exited 0 both times it ran, but neither call was free of noise: the lib tests intermittently failed to compile on an in-flight edit in `tomlctl/src/backlog/convert.rs` (an `ErrorKind` comparison without `PartialEq`). The first call passed the first and narrow checks with accept checks 2 to 4 as noise; the second passed 2 to 4 with the narrow check and the first as noise. The task's files did not change between them beyond the formatter's fix in the first call, so each check has passed once on the final code.

A run finished with `--incomplete` counts as finished, as the design's wording has it.
