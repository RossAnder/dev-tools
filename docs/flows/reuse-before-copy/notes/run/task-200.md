Status: done — `text_or_empty` reads a null optional field as left out, and `parse_accept` calls it for `backlog`

```toml run-note
files_touched = ["tomlctl/src/plan/run_look.rs", "tomlctl/src/plan/gate/record.rs"]

[[provides]]
symbol = "run_look::text_or_empty"
path = "tomlctl/src/plan/run_look.rs"
use = "read a payload's optional text, empty when the key is absent or null"
changed = "a null value now reads as left out instead of being refused"

[[reuse]]
need = "read a payload's optional text field that may be null"
found = "tomlctl/src/plan/run_look.rs text_or_empty"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 200"
result = "pass"
```

## What changed

- `tomlctl/src/plan/run_look.rs`: `text_or_empty` treats JSON null like an absent key; added the test `a_null_optional_field_reads_as_left_out`.
- `tomlctl/src/plan/gate/record.rs`: `parse_accept` reads `backlog` through `text_or_empty`; its own reader is gone.

What a present user sees differently:

- `plan run gate --accept`: nothing. Null `backlog` still reads as empty, and another type is refused with the same words.
- `plan run look`: a null `backlog` or surface `word` is now read as left out instead of refused.
- `plan run look`: a null `answer` (top level or surface) is still refused, but the message is now the "is `` — expected one of" form an absent `answer` already gets, not `must be a string`.
- `plan run visual`: a null `class`, `location`, `detail` or `note` of a defect is now read as empty instead of refused. Its `why` and `backlog` are required and still refuse null.
