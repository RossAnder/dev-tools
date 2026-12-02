Status: done — tasks show adds the part every requested path needs, and an --omit of a section or an unprinted field is accepted

```toml run-note
files_touched = [
  "tomlctl/src/tasks/show.rs",
  "tomlctl/src/output.rs",
  "tomlctl/tests/tasks_read.rs",
  "claude/skills/tomlctl/references/tasks.md",
]

[[deviations]]
what = "print_one_or_rows_satisfied removes from --omit each satisfied path no row carries, then emits with the trimmed options, rather than threading a skip list into validate_omit_paths"
why = "validate_omit_paths sits under emit_one and emit_rows, which every emitter in output.rs calls; a satisfied path no row carries is a no-op to omit, so dropping it before emit is equivalent and touches no shared signature. Alternatives weighed: a new OutputOpts field (breaks the struct literal in cli/dispatch.rs, outside this task) or a parameter on emit_one/emit_rows (churns every internal caller)."
means = "detail: a pub(crate) variant of print_one_or_rows taking the omit paths the caller treats as satisfied, which validate_omit_paths skips"

[[deviations]]
what = "A section name counts as satisfied only when the whole --omit path is the name (`body`, `spec`), not when it is the first segment of a dotted path (`spec.outcome`)"
why = "a dotted path names a field; when its part is shown it should still be validated like any other path"
means = ""

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml --all-targets"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check tomlctl/src/tasks/show.rs tomlctl/tests/tasks_read.rs (and stdin check of tomlctl/src/output.rs)"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests tasks::show::tests"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^tasks_read::auto_with_/)'"
result = "not-run"
```

## What changed

- `tomlctl/src/output.rs`: added `requested_paths(opts)` (the `--select`, `--get`, `--template` placeholder and `--rows` paths) and `print_one_or_rows_satisfied(rows, satisfied)`, which accepts a satisfied `--omit` path no row carries instead of refusing it; a path a row carries is still dropped. Output with no projection flag goes through the unchanged `print_one_or_rows`.
- `tomlctl/src/tasks/show.rs`: `dispatch` widens `--with` with `with_requested` before building rows: each requested path's first segment adds the part that prints it, plus `summary` when `--with` was empty. `part_of` now maps the summary fields (`ref`, `title`, `effort`, `status`, `checkpoint`, `files`, `needs`, `coupling`) to `ShowPart::Summary`; `prints` treats `files` as printed by the files part too. `omit_satisfied` lists the `--omit` paths that are a section name (read from `ShowPart`'s clap values, so no second list) or a field of a part not printed. `name_missing_part` and its `TaggedError` import are deleted, having no caller. Two unit tests cover `with_requested` and `omit_satisfied`.
- `tomlctl/tests/tasks_read.rs`: `a_path_under_a_part_left_out_names_its_with_flag` became `a_path_under_a_part_left_out_is_printed` (asserts `detail`/`action` print; an unknown path is still refused without a `--with` hint). Added `auto_with_select_id_and_detail_prints_detail`, `auto_with_a_summary_field_beside_with_body_is_printed`, `auto_with_omit_of_a_section_on_the_summary_shape_succeeds` and `auto_with_template_paths_add_their_part`.
- `claude/skills/tomlctl/references/tasks.md`: the paragraph that described the `--with` hint now says requested paths add their part and which `--omit` paths are accepted.

The accept check (`tasks_read::auto_with_`) is marked Run by: gate and was not run here. One run of the lib tests failed to compile on errors outside these files (a sibling's in-flight edit); the rerun passed.
