Status: done — both role refusals name the roles through one private function

```toml run-note
files_touched = ["tomlctl/src/review/query.rs"]

[[provides]]
symbol = "roles_where"
path = "tomlctl/src/review/query.rs"
use = "name the roles that pass a test, as `a, b or c`; private to the module"
changed = ""

[[provides]]
symbol = "refuse_unprinted"
path = "tomlctl/src/review/query.rs"
use = "refuse a field of a finding that the role never prints"
changed = "the roles it names end in `or` rather than a comma when there is more than one"

[[reuse]]
need = "join names as `a, b or c`"
found = "tomlctl/src/review/query.rs, the inline join in show"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 206"
result = "pass"
```

## What changed

`tomlctl/src/review/query.rs`: the join that `show` held for the cell refusal is now the private function `roles_where`, which takes the test on a role. `show` and `refuse_unprinted` both call it.

What a present user sees: the refusal of a `--select`, `--where*` or `--count-by` field that a role never prints now ends its role list with `or` (`a, b or c`, `a or b`) instead of commas alone. A list of one role reads as before. The cell refusal reads as before.
