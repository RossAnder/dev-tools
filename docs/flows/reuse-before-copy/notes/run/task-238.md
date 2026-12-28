Status: done — a line position is refused on `file`, `target_file`, `fix_files` and `owner`, and still allowed on `instances`

```toml run-note
files_touched = ["tomlctl/src/review/fields.rs", "tomlctl/src/review/schema_out.rs", "tomlctl/tests/review_add.rs"]

[[provides]]
symbol = "PathForm::Site"
path = "tomlctl/src/review/fields.rs"
use = "a review field holding a path that may end in a line position"
changed = "`PathForm::Path` now refuses a path with a position after it"

[[reuse]]
need = "the path part of a site with a line position"
found = "tomlctl/src/convert.rs site_path"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 238"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(only_an_instance_may_name_a_position) | test(a_position_on_a_fix_file_or_owner_is_refused) | test(absolute_or_backslash_path_is_refused) | test(schema_agrees_with_field_catalogue)'"
result = "pass"
```

## What changed

- `tomlctl/src/review/fields.rs`: `instances` moved to the new `PathForm::Site`, whose path is checked
  after `site_path` drops the position. A `PathForm::Path` text that `site_path` shortens is refused
  with `names a position; give the path alone`. Surrounding whitespace alone does not count as a
  position. A unit test covers a line, a range and a column on each of the five fields.
- `tomlctl/src/review/schema_out.rs`: the description of a path field says `no line position`, and
  that of `instances` says `may end in a line position`.
- `tomlctl/tests/review_add.rs`: `review add` refuses a row with a position in `fix_files` and
  `owner`, and the same row without them lands.

The review reference page already says that only an `instances` entry may end in a position, so it
needed no change. The `file` of a cell's rule-out entry is checked apart from these fields and still
accepts a position; the finding does not name it, so it was left.
