Status: done — convert::put_text is the one helper that stores a text under a key

```toml run-note
files_touched = [
  "tomlctl/src/convert.rs",
  "tomlctl/src/plan/schema_look.rs",
  "tomlctl/src/review/store.rs",
  "tomlctl/src/tasks/surfaces.rs",
]

[[provides]]
symbol = "convert::put_text"
path = "tomlctl/src/convert.rs"
use = "store a text under a key of a TOML table as given, leaving an empty one out"
changed = "a look written to plan.toml now leaves out an empty why, backlog or word"

[[reuse]]
need = "store a text under a key of a TOML table"
found = "put in plan/schema_look.rs, put_text in tasks/surfaces.rs and review/store.rs"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 96"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --lib -E 'test(an_empty_text_is_left_out_and_reads_as_a_stored_empty_one)'"
result = "pass"
```

## What changed

- `tomlctl/src/convert.rs`: added `put_text`, its line in the module header, and the test `a_blank_text_is_left_out_of_the_table`.
- `tomlctl/src/tasks/surfaces.rs`: dropped its own `put_text`; each call passes `&lf(..)`, so surfaces are written as before.
- `tomlctl/src/review/store.rs`: dropped its own `put_text` and imports the one in `convert`; the text is stored as given, as before.
- `tomlctl/src/plan/schema_look.rs`: dropped `put`; each call passes `&lf(..)`. Added a test that empty texts are left out, and that a stored look holding the empty keys reads the same.

What users of the store will see changed: a look written from now on has no `why`, `backlog` or `word` key when that text is empty. A stored look with the empty keys reads as before. The list keys of a looked surface are written as before.
