Status: done — one list gives every path a fix edits, so `--all` holds a test removal named only in `fix_files`

```toml run-note
files_touched = [
  "tomlctl/src/review/store.rs",
  "tomlctl/src/review/select.rs",
  "tomlctl/src/review/schedule.rs",
  "tomlctl/src/review/fields.rs",
  "tomlctl/tests/review_schedule.rs",
  "claude/skills/tomlctl/references/review-apply.md",
]

[[provides]]
symbol = "review::store::Finding::edited_paths"
path = "tomlctl/src/review/store.rs"
use = "every path a finding's fix edits, its edit target first"
changed = "returns a list, trimmed and without repeats, that includes `fix_files`; a `target_file` of spaces alone counts as absent"

[[provides]]
symbol = "review::fields::edited_paths"
path = "tomlctl/src/review/fields.rs"
use = "the same paths from a row's loose fields, as routing reads them, neither trimmed nor deduplicated"
changed = "takes `fix_files` as a fourth argument and lists them last"

[[reuse]]
need = "the paths a finding's fix edits"
found = "tomlctl/src/review/store.rs Finding::edited_paths"
did = "extended"

[[reuse]]
need = "drop repeated paths in first-seen order"
found = "tomlctl/src/convert.rs distinct"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 158"
result = "pass"
```

## What changed

- `fields.rs`: `edited_paths` takes `fix_files` too, and `route` passes them in rather than chaining
  them on. Routing matches the same paths in the same order as before. The catalogue comment that
  said `edited_paths` never reads `fix_files` is corrected.
- `store.rs`: `Finding::edited_paths` includes `fix_files`, trims, and drops blanks and repeats.
- `select.rs`: the hold on test removals reads that list.
- `schedule.rs`: its own `edited` helper is gone. Groups and rows borrow the finding's paths, and a
  row's files are deduplicated by `convert::distinct`.
- `review-apply.md`: the Selection rule names `fix_files` beside `instances`.
- `review_schedule.rs`: a new test covers a removal held through `fix_files` and one held through
  `instances`, a removal and a change that `--all` still takes, and an explicit id scheduling a held
  finding.
