Status: done — a check that found no duplicate now gives no count of own copies

```toml run-note
files_touched = ["tomlctl/src/plan/schema_duplicates.rs", "claude/skills/tomlctl/references/plan-duplicates.md"]

[[provides]]
symbol = "DuplicateCheck::own_shipped"
path = "tomlctl/src/plan/schema_duplicates.rs"
use = "count the shipped duplicates the checked change wrote a copy of"
changed = "a check that found no duplicate now gives no count, where it gave zero"

[[reuse]]
need = "leave the count of own copies out for an empty check"
found = "tomlctl/src/plan/schema_duplicates.rs own_shipped"
did = "extended"

[[tangential]]
kind = "debt"
area = "tomlctl/src/plan/duplicates.rs"
summary = "The doc comment on the `own` field of `Figures` does not name an empty check among the cases that give `None`"
why = "A reader may take its two cases as the only ones"
proposal = "Add the case of a check that found no duplicate to that comment"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 36"
result = "pass"
```

## What changed

- `tomlctl/src/plan/schema_duplicates.rs`: `own_shipped` returns `None` when `found` is empty, and its doc comment says so. The text line and the digest both read it. No test was changed.
- `claude/skills/tomlctl/references/plan-duplicates.md`: the paragraph on the count says that a check with no duplicate gives none.
