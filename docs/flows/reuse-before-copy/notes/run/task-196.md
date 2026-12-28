Status: done — `review show` builds the roles that print a cell from `Role::ALL`

```toml run-note
files_touched = ["tomlctl/src/review/query.rs"]

[[reuse]]
need = "join names with commas and a last `or`"
found = ""
did = "new"

[[reuse]]
need = "list the roles that see a record"
found = "tomlctl/src/review/query.rs role_sees"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 196"
result = "pass"
```

## What changed

`tomlctl/src/review/query.rs`: the refusal in `show` for a role with no cell projection now names the roles by filtering `Role::ALL` through `role_sees(_, Record::Cell)`, joined with commas and a last `or`.

The joining is not shared with `refuse_unprinted`, which joins with commas only, so the two do not read the same way.

The text for today's roles is unchanged by reading the field catalogue: every `Cell` field has the `CELL_ASSIGNMENT` or `RECORD_STATE` visibility, which together show to finder, orchestrator and report, in the order `Role::ALL` lists them. No test asserts the message.
