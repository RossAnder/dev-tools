Status: done — `review list` and `review show` refuse a finding field their role never prints, naming the roles that do

```toml run-note
files_touched = ["tomlctl/src/review/query.rs", "tomlctl/src/review/fields.rs", "tomlctl/tests/review_query.rs", "claude/skills/tomlctl/references/review.md"]

[[provides]]
symbol = "review::fields::prints"
path = "tomlctl/src/review/fields.rs"
use = "whether a role's projection shows a named field on any row of a record"
changed = ""

[[provides]]
symbol = "FieldSpec::shows"
path = "tomlctl/src/review/fields.rs"
use = "whether some row a role reads carries this field, a counted-only field being on none"
changed = ""

[[reuse]]
need = "which role prints which finding field"
found = "tomlctl/src/review/fields.rs FIELDS"
did = "called"

[[reuse]]
need = "ask whether a role sees a field"
found = "tomlctl/src/review/query.rs role_sees, which read the visibility column inline"
did = "extended"

[[reuse]]
need = "the flags and values of the --where* options"
found = "tomlctl/src/query.rs WhereFilters::families"
did = "called"

[[reuse]]
need = "the keys a backlog row carries"
found = "tomlctl/src/review/query.rs backlog_row"
did = "called"

[[tangential]]
kind = "defect"
area = "claude/skills/apply-engine/SKILL.md"
summary = "The brief step tells the orchestrator to run `tomlctl review show <passing ids> --scope <scope> --template '{id}: {summary}'` with no `--for`, which `review show` requires."
why = "The command as written is refused, so the intent lines cannot be taken from it as told."
proposal = "Add `--for orchestrator` to that command."

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 152"
result = "pass"
```

## What changed

- `tomlctl/src/review/fields.rs`: `FieldSpec::shows` and `prints` read the visibility columns of the catalogue. A field a role only sees counted, such as `instances` for the orchestrator, is on no row.
- `tomlctl/src/review/query.rs`: `refuse_unprinted` checks the first segment of each `--select`, `--where*` and `--count-by` path. It runs whether or not any finding matches. `role_sees` now uses `FieldSpec::shows`.
- `tomlctl/tests/review_query.rs`: refusals, accepted optional fields, cells, and names outside the finding fields.
- `claude/skills/tomlctl/references/review.md`: one paragraph under Roles. The page is 529 lines, under its 600-line ceiling.

## Choices made

- With `--count` or `--count-by`, `--select` is not checked: it reads the keys of the counts, and a key such as `evidence` under `--count-by blocked_on` is also a field name.
- `review show` with a cell among its ids also accepts the fields that cell prints, and with cells alone checks nothing.
- The `backlog` role prints a rebuilt object, not the catalogue's fields. What it carries is read off `backlog_row` run on a finding with every field, so there is no second list. `file` is therefore refused there and `proposal` accepted.
- `--get`, `--omit` and `--template` alone behave as before. A `--template` path given beside `--select` is added to the select list by the shared output code, so an unprinted one is refused under the name `--select`.

## Documented calls

Every `review list` and `review show` call under `claude/` that carries a `--select`, `--where*` or `--count-by` names fields its role prints; none is refused by this rule. The five shaped `review list` forms (in `area-cleanup.md`, `finish.md` and `codebase-review.md`) were run with the new build against this flow's store and exited 0. One call fails for an older reason, recorded above: the `apply-engine` one without `--for`.
