Status: done — plan drift matches folder entries through claims::owns for affected rows, own work and decisions

```toml run-note
files_touched = ["tomlctl/src/plan/drift.rs", "tomlctl/src/plan/view.rs", "tomlctl/tests/plan_drift.rs"]

[[deviations]]
what = "bind_names tests a path bind in both directions, claims::owns(bind, file) || claims::owns(file, bind), rather than one owns call"
why = "the old test was bind-owns-row-file; the task adds row-folder-owns-bind, so both directions are needed to keep the old behaviour and gain the new one"
means = "route bind_names' path-bind test through claims::owns"

[[deviations]]
what = "own_work builds a claims::Claims with no exact-only paths and the exemption is own.holds(dirty path)"
why = "the detail asks for the exemption per dirty path; Claims::holds is exactly that test, and plan drift has no exact-only stores to add since both flow directories are skipped before matching"
means = ""

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml --all-targets"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check tomlctl/src/plan/drift.rs tomlctl/src/plan/view.rs tomlctl/tests/plan_drift.rs"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^plan_drift::folder_entry_/)'"
result = "not-run"
```

## What changed

- `tomlctl/src/plan/drift.rs`: the `names` helper is gone. `own_work` returns a `Claims` of the started, uncommitted rows' entries; a dirty path is exempt when `own.holds(path)`. `affected_tasks` now selects the changed (and dirty) paths some row entry owns, and a new `matched` helper reports them in entry order: an entry a path equals canonically is listed as written (so `./src/a.rs` and `src\c.rs` still report as written), and a path beneath a folder entry is listed itself, never the folder. `affected_decisions` selects a path bind when it owns some changed path and lists a commit when any of its files is owned by a hit bind. The flow-directory skip in `uncommitted_files` and `parse_commits` is unchanged, and output keys are unchanged.
- `tomlctl/src/plan/view.rs`: `bind_names`' path-bind test goes through `claims::owns` in both directions, so a row holding a folder sees decisions bound to files beneath it. Nothing else changed.
- `tomlctl/tests/plan_drift.rs`: four `folder_entry_` cases — a committed change beneath a pending row's folder (files lists `packages/a.ts`); a dirty file beneath a done, uncommitted row's folder is own work, and once that row records a commit the pending row naming the file is affected; a dirty file beneath a pending row's folder is listed under files and uncommitted; a decision binding `packages` is listed with `binds_hit ["packages"]` and the hand commit.

The accept check is `Run by: gate` and builds, so it was not run here; clippy over all targets (tests included) compiles cleanly.
