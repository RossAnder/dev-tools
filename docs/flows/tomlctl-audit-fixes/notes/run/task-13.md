Status: done — a row report reads a header-only path without --header, and the skill's --omit body example is replaced

```toml run-note
files_touched = ["tomlctl/src/output.rs", "tomlctl/tests/output_nesting.rs", "claude/skills/tomlctl/SKILL.md"]

[[deviations]]
what = "The header-carries test detaches the row field from a clone of the report and validates each path against it with validate_paths, rather than calling RowHeader::carries"
why = "RowHeader::carries is private to convert.rs, which this task does not hold; detach plus validate_paths gives the same answer (a path under the row field never counts as a header path) from inside output.rs"
means = ""

[[checks]]
command = "rustfmt --edition 2024 --check < tomlctl/src/output.rs"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check tomlctl/tests/output_nesting.rs"
result = "pass"

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml --all-targets"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"

[[checks]]
command = "! grep -q -- '--omit body' claude/skills/tomlctl/SKILL.md"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- output::tests"
result = "not-run"
```

## What changed

- `tomlctl/src/output.rs`: `emit` now takes the existing `--header` branch for a report whose rows sit in a named field when `header_only_paths` holds: there is at least one requested path (`requested_paths`: `--select`, `--get`, template paths), no requested path resolves on any row, the header (the report with its row field detached) carries every one, and neither `--where*` nor `--limit` is set. A template that fails to parse never reroutes, so its own error surfaces. A path any row carries is never read from the header. With an empty row set no row carries anything, so `tasks check --get ok` on a clean store also reads the header. Unit tests: the old `a_header_path_on_the_rows_points_at_header` became `header_fallback_reads_a_header_only_path_without_header`, `header_fallback_leaves_a_path_any_row_carries_on_the_rows` and `header_fallback_is_refused_under_where_or_limit` (the hint naming `--header` still shows under `--where`/`--limit`, and `nope`/`items`/`items.id` still name no `--header`). The redundant `--rows items --get total` case in `rows_on_a_row_report_is_refused_unless_it_names_the_row_field` now asserts the value `3` prints.
- `tomlctl/tests/output_nesting.rs`: `a_header_field_read_off_the_rows_points_at_header` split into `header_fallback_reads_a_header_field_without_header` (`tasks check --get ok` matches `--header --get ok`; `backlog check --get verdict` prints `novel`) and `header_fallback_is_refused_under_limit_and_a_typo_names_no_header`.
- `claude/skills/tomlctl/SKILL.md`: the Rows versus header paragraph says when a header field is read without `--header`. The example now reads `tasks show 3 --slug auth-overhaul --with body --omit detail --max-chars 80 --lines`.

I checked the Rows and header table for header names that are also row fields. `backlog check` candidates carry `id, summary, score, reason, status, seen_count, context, evidence_files, promoted_to`, and none of those is `verdict`, `dedup_id` or `thresholds`. None of the other listed reports name the same field in both places. Where one did, the row would win, since any match on a row stops the reroute.

The extra narrow run `cargo test --lib -- output::tests` did not compile: E0425 in a sibling's in-flight `crate::plan::claims::overlaps` import, a file this task does not hold. The `header_fallback_` accept check is the gate's to run. Clippy was clean on the tree as it stood just before that run.
