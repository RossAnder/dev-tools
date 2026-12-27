Status: done — the add-entry test, the datetime conversion and the parent-folder rule each have one home

```toml run-note
files_touched = [
  "tomlctl/src/plan/check.rs",
  "tomlctl/src/plan/records.rs",
  "tomlctl/src/review/stats.rs",
  "tomlctl/src/review/bounds.rs",
  "tomlctl/src/review/cells/mod.rs",
  "tomlctl/src/review/survey.rs",
]

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 31"
result = "pass"
```

## What changed

- `plan/check.rs`: `added_after_approval` reads the trail through `origin::add_entries`.
- `plan/records.rs`: the `--digest-at` check reads the start time through `crate::time::instant`; the refusal text is unchanged.
- `review/stats.rs`: `first_approval` reads approval times through `crate::time::instant`.
- `review/cells/mod.rs`: `parent_dir` is `pub(super)`, so it is visible to the review module only.
- `review/bounds.rs`: `folder_of` keeps its signature and calls `parent_dir` after stripping the line number and normalising the path.
- `review/survey.rs`: its own `parent_dir` is gone; its callers use the one in `cells`.

`check.rs` and `bounds.rs` already carried uncommitted edits from earlier tasks before this one; those were left as they were.
