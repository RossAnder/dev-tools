Status: done — stray keys, wrong types, the strict read and the plain refusal are each worded or built once

```toml run-note
files_touched = [
  "tomlctl/src/backlog/check.rs",
  "tomlctl/src/backlog/fields.rs",
  "tomlctl/src/backlog/seen.rs",
  "tomlctl/src/cli/types/shared.rs",
  "tomlctl/src/items/mod.rs",
  "tomlctl/src/items/ndjson.rs",
  "tomlctl/src/plan/milestone.rs",
  "tomlctl/src/plan/records.rs",
  "tomlctl/src/plan/surface_brief.rs",
  "tomlctl/src/review/escalation.rs",
  "tomlctl/src/review/reproduce.rs",
  "tomlctl/src/review/store.rs",
  "tomlctl/src/tasks/add.rs",
  "tomlctl/src/tasks/store.rs",
  "tomlctl/src/tasks/update.rs",
  "tomlctl/src/ui_capture.rs",
]

[[provides]]
symbol = "items::json_string, items::json_strings"
path = "tomlctl/src/items/ndjson.rs"
use = "read a JSON value as a text or a list of texts, or get the words that refuse it, with no line number"
changed = ""

[[provides]]
symbol = "cli::strict_read"
path = "tomlctl/src/cli/types/shared.rs"
use = "the strict read flags of a write verb, from its write flags; the review verbs call it as store::read_args"
changed = ""

[[provides]]
symbol = "tasks update --ndjson refusal of stray keys"
path = "tomlctl/src/tasks/update.rs"
use = "refuse a row's stray keys, saying first where a dotted spec key or a set field belongs"
changed = "every misplaced key gets its hint, not only the first stray key; when a stray key has no hint, the shared words follow and name them all"

[[provides]]
symbol = "stray-key refusals of tasks add-many, backlog seen, backlog check, review escalation record and review reproduce"
path = "tomlctl/src/items/ndjson.rs"
use = "refuse a row holding keys the verb does not take"
changed = "all stray keys are named at once, as `unknown keys ... — expected one of ...`; add-many says key where it said field, and the two review verbs give one reason in place of one per key"

[[reuse]]
need = "refuse the stray keys of a row"
found = "tomlctl/src/items/ndjson.rs unknown_keys and check_row_keys"
did = "called"

[[reuse]]
need = "the wrong-type words of a JSON text or list, without a line"
found = "tomlctl/src/items/ndjson.rs row_string and row_strings"
did = "extended"

[[reuse]]
need = "the strict read flags of a write verb"
found = "tomlctl/src/review/store.rs read_args"
did = "extended"

[[reuse]]
need = "a validation refusal that is its message alone"
found = "tomlctl/src/errors.rs refusal"
did = "called"

[[tangential]]
kind = "debt"
area = "tomlctl/src/backlog/triage.rs"
summary = "parse_batch at tomlctl/src/backlog/triage.rs:702 refuses an unknown row key in its own words (`is not a triage row key; accepted:`) and names only the first one"
why = "It is a seventh reader of the kind this change folded in, missed by the duplicate check, so `backlog triage --ndjson` still differs from every other batch verb"
proposal = "Call items::check_row_keys with its ROW_KEYS"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 106"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --lib -E 'test(/a_row_with_two_stray|ndjson::|backlog::fields|backlog::check::|review::(reproduce|escalation|store)|tasks::(update|add|store)|ui_capture|surface_brief|row_key/)'"
result = "pass"
```

## What changed

- `items/ndjson.rs`, `items/mod.rs`: `json_string` and `json_strings` hold the three wrong-type refusals. `row_string` and `row_strings` add the line to them, with the same text as before.
- `backlog/fields.rs`: `Given::from_json` calls those two and keeps its rule that `null` clears. Its refusal closure is `errors::refusal`.
- `backlog/seen.rs`, `backlog/check.rs`, `tasks/add.rs`: call `check_row_keys`.
- `tasks/update.rs`: `stray_keys` puts the two hints ahead of the shared words. A row whose stray keys all have a hint gets the hints alone, so a row with one misplaced key reads as it did.
- `review/escalation.rs`, `review/reproduce.rs`: push the text of `unknown_keys` as one reason. `review escalation record --index` shares the row reader, so its refusals change too.
- `cli/types/shared.rs`: `strict_read` is the moved `read_args`. `review/store.rs` re-exports it under the old name, and `plan/records.rs`, `plan/milestone.rs`, `tasks/store.rs` and `tasks/update.rs` call it.
- `ui_capture.rs`, `plan/surface_brief.rs`: call `errors::refusal`.

Every refusal is still of kind `validation`, and batch refusals still carry `ndjson` as their argument where they did.

Each of the six verbs' row readers has a unit test named `a_row_with_two_stray_keys_is_refused_naming_both`. The one in `tasks/update.rs` also covers a row that mixes a misplaced key with an unknown one, and a row of two misplaced keys. The hand-run selection passed 121 tests.
