Status: done — a bare `--where` datetime matches as `@datetime:` does, and every `--where*` and `tasks update --set` pair is split by `fields::split_pair`; an offset spelled `+00:00` still does not match `Z`

```toml run-note
files_touched = ["tomlctl/src/query.rs", "tomlctl/src/tasks/update.rs"]

[[deviations]]
what = "renamed `full_datetime_rhs_still_matches_exactly` to `a_bare_datetime_matches_by_value` and extended it, in place of extending it under its old name"
why = "the accept check selects the new name, and the old name says the match is exact; a second test would have repeated the first"
means = "the detail's `Extend full_datetime_rhs_still_matches_exactly`"

[[reuse]]
need = "split a KEY=VALUE flag"
found = "tomlctl/src/fields.rs split_pair"
did = "called"

[[reuse]]
need = "compare a datetime field with a query value"
found = "tomlctl/src/convert.rs cmp_datetime"
did = "called"

[[reuse]]
need = "a validation refusal that is its message alone"
found = "tomlctl/src/errors.rs refusal"
did = "called"

[[tangential]]
kind = "defect"
area = "tomlctl/src/convert.rs"
summary = "`cmp_datetime` compares two full datetimes by their Display text, so the same instant written with another offset (`+00:00` against `Z`, or `+01:00`) neither equals nor orders correctly"
why = "`--where 'd=2026-01-01T10:00:00+00:00'` counts 0 rows where the row holds `2026-01-01T10:00:00Z`, with no error; the typed and ordered predicates share the function"
proposal = "compare the instants when both sides carry a date, a time and an offset, and keep the text comparison otherwise"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 81"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(an_empty_presence_key_is_a_validation_refusal)'"
result = "pass"
```

## What changed

`tomlctl/src/query.rs`

- `datetime_eq_str` parses the value and compares through `cmp_datetime`, so the space-separated spelling
  finds its row.
- `split_kv` is gone. `predicate_kv` calls `split_pair`, so a missing `=` or an empty key is refused as
  `validation` and names its flag.
- The empty-key refusals of `--where-has` and `--where-missing` are `validation` too, with the same words.
- The `split_kv` test became `a_pair_without_an_equals_sign_names_its_flag`, which asserts the kind and the
  flag. `an_empty_presence_key_is_a_validation_refusal` is new.

`tomlctl/src/tasks/update.rs`

- `--set` is split by `split_pair`.

`tomlctl/src/fields.rs` needed no edit: `split_pair` fits as it stands.

## What users will see

- A `--where*` value without `=` reads `` `--where-gt foo` needs the form KEY=VALUE ``. It no longer quotes the
  `status=open` example.
- A `--where*` key with an empty dotted segment, such as `a.=1`, is refused. It used to be accepted and match
  no field.
- `tasks update --set foo` has the new wording, and `--set =x` is refused for its empty key before the
  settable-field check. Both were `validation` already.

## What is left

A run of the built binary over a scratch file confirmed the space-separated spelling and the `--where-gt foo`
refusal. It also showed the limit recorded above: a different spelling of the offset still finds nothing. The
finding asks for `cmp_datetime`, and changing that function would alter the ordered predicates, which no
finding here names, in a file this task does not hold.
