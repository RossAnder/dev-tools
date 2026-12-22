Status: done — the local-mode exclude block is read through one `block_patterns` in the migrate module

```toml run-note
files_touched = ["xtask/src/migrate/mod.rs", "xtask/src/migrate/apply.rs", "xtask/src/migrate/classify.rs"]

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 73"
result = "pass"
```

## What changed

- `xtask/src/migrate/mod.rs`: `block_patterns` moved here, beside the two marker constants.
- `xtask/src/migrate/apply.rs`: its own copy removed; it imports the shared one. `restore_exclude` still finds the end marker itself.
- `xtask/src/migrate/classify.rs`: `exclude_block` keeps its early return on a text with no start marker and runs its two tests over the lines `block_patterns` yields. The test module imports the end marker, which the non-test code no longer uses.

One narrow difference follows from reading by lines: the block's markers are now matched as whole lines (trailing whitespace ignored), where `exclude_block` matched them as substrings. It could show only in an exclude file hand-edited so that a marker shares its line with other text. tomlctl's `rewrite_exclude_block` already matches the start marker as a whole line.

`apply.rs` was also named among the sibling files. It is in this task's files too, and only the edits above were made to it.
