Status: done — all ten findings are fixed, each test the detail asks for is in place, and the task check passes

```toml run-note
files_touched = [
  "tomlctl/src/concern_owners.rs",
  "tomlctl/src/plan/claims.rs",
  "tomlctl/src/plan/emit.rs",
  "tomlctl/src/review/bounds.rs",
  "tomlctl/src/cli/types/owners.rs",
  "tomlctl/tests/tasks_write.rs",
  "tomlctl/tests/review_reconcile.rs",
  "tomlctl/tests/review_runs.rs",
  "claude/skills/tomlctl/references/owners.md",
  "claude/skills/tomlctl/references/tasks-write.md",
  "claude/skills/tomlctl/references/review-apply.md",
]

[[deviations]]
what = "The existing test append_mints_then_replaces_the_same_concern now expects the held glob to survive, where it expected no paths"
why = "It calls append, which record_each uses and which now extends the held paths; clearing is tested through append_all instead"
means = "none: a consequence of the merge rule that the detail does not mention"

[[tangential]]
kind = "defect"
area = "tomlctl/src/plan/drift.rs"
summary = "Other git log readers may also take signature text as data when log.showSignature is true"
why = "The unowned-commit log and patch_ids in plan/drift.rs, and the co-change log in review/survey.rs, parse git log output without --no-show-signature. Read from the code, not reproduced"
proposal = "Pass --no-show-signature in each git log call whose output is parsed"

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 33"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast -E 'test(/concern_owners::/) + test(/plan::claims::/) + test(/review::bounds::/) + test(/^tasks_write::owner_note/) + test(/^review_reconcile::reconcile_appends/) + test(/^review_runs::flow_bounds/) + test(/^owners::/)'"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/flow_bounds/)'"
result = "pass"
```

## What changed

- `tomlctl/src/concern_owners.rs`: a private `HeldPaths` enum (`Extend`, `Replace`) is passed to
  `place` and `set_ownership`. `append`, which `record_each` calls, extends a held entry's paths;
  `append_all`, which `owners add` calls, replaces them and clears them when none are given. Both go
  through a new private `write_rows`. `touched` uses `overlaps_folded`, so a folder finds the owners
  inside it. New tests cover the kept `added` date, the two path rules and the folder match, and the
  append test now gives its replacing owner in an uncanonical spelling.
- `tomlctl/src/plan/claims.rs`: `overlaps_folded` beside `overlaps`, with assertions.
- `tomlctl/src/plan/emit.rs`: `files_conflict` uses `overlaps_folded`; the doc comment of
  `list_round` is back on `list_round`.
- `tomlctl/src/review/bounds.rs`: `touched` passes `--no-show-signature`. A new test pins the
  backlog, inputs and owners stores as shared records.
- `tomlctl/src/cli/types/owners.rs`: the `--touching` help says the owner is, holds or lies inside
  the path.
- `tomlctl/tests/tasks_write.rs`: a refused owner entry does not stop the next one, and a stamp
  keeps the held paths.
- `tomlctl/tests/review_reconcile.rs`: two findings of one concern keep both sites, and a two-line
  summary is folded to one line.
- `tomlctl/tests/review_runs.rs`: signed commits under `log.showSignature=true`. With the flag taken
  out for one run, the test failed with the `Good "git" signature` line and `docs/z.md` in the
  scope; with it back, it passes. It signs with a throwaway SSH key and skips when `ssh-keygen` is
  absent.
- `owners.md`, `tasks-write.md` and `review-apply.md` state the merge rule.

`tomlctl/src/tasks/update.rs` needed no edit: it already gives no paths, and the merge happens in
the record.

The accept check `review reproduce-status` is the gate's and was not run here.
