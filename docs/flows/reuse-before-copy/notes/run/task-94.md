Status: done — payload objects and NDJSON rows are checked by one set of helpers that name every unknown key; the task check still exits 1 on the one accept check whose granted correction is not stored yet

```toml run-note
files_touched = [
  "tomlctl/src/items/mod.rs",
  "tomlctl/src/items/ndjson.rs",
  "tomlctl/src/plan/records.rs",
  "tomlctl/src/plan/request.rs",
  "tomlctl/src/plan/run_duplicates.rs",
  "tomlctl/src/plan/run_look.rs",
  "tomlctl/src/plan/run_report.rs",
  "tomlctl/src/plan/run_visual.rs",
  "tomlctl/tests/plan_duplicates.rs",
]

[[deviations]]
what = "run_duplicates.rs checks an outcome row with `check_row_keys` instead of `run_look::check_keys`"
why = "the row is an NDJSON row and the words are the same, `line N: unknown keys ...`"
means = "run_duplicates.rs drops its one-key-at-a-time loop over `run_look::check_keys`"

[[deviations]]
what = "`plan handover set` in records.rs also reads the task store through `store::load_tasks`"
why = "it wrote out the same strict read inline in a file this task holds; the finding lists only request.rs here. The alternative was to leave a known copy behind"
means = "F383 names request.rs alone among this task's files"

[[provides]]
symbol = "items::unknown_keys"
path = "tomlctl/src/items/ndjson.rs"
use = "the words for every key of a JSON object that is not in an accepted list, or none"
changed = ""

[[provides]]
symbol = "items::check_row_keys"
path = "tomlctl/src/items/ndjson.rs"
use = "refuse an NDJSON row holding unknown keys, naming its line"
changed = "moved from records.rs; a row with several unknown keys is refused naming all of them, not the first"

[[provides]]
symbol = "run_look::check_keys"
path = "tomlctl/src/plan/run_look.rs"
use = "refuse a JSON payload object holding unknown keys, naming where it sits"
changed = "several unknown keys are all named, not the first; one reads as before"

[[provides]]
symbol = "run_look::entries"
path = "tomlctl/src/plan/run_look.rs"
use = "the objects under a payload's key, none when the key is absent"
changed = ""

[[provides]]
symbol = "run_look::text"
path = "tomlctl/src/plan/run_look.rs"
use = "a payload's required text, trimmed, refused when absent or blank"
changed = "`plan run look` refuses a `why` or an `id` that is no string with `must be a non-empty string`, not `must be a string`"

[[provides]]
symbol = "run_look::text_or_empty"
path = "tomlctl/src/plan/run_look.rs"
use = "a payload's optional text, trimmed, empty when the key is absent"
changed = "`plan run visual` now stores a defect's class, location, detail and note trimmed"

[[reuse]]
need = "check a payload object's keys and read its entries and texts"
found = "tomlctl/src/plan/run_look.rs check_keys; run_visual.rs entries and text"
did = "extended"

[[reuse]]
need = "check an NDJSON row's keys"
found = "tomlctl/src/plan/records.rs check_keys"
did = "extended"

[[reuse]]
need = "a validation refusal that is its message alone"
found = "tomlctl/src/errors.rs refusal"
did = "called"

[[reuse]]
need = "find a task row, its spec, a milestone, and refuse an unknown task"
found = "tomlctl/src/tasks/schema.rs Store::find, spec_for, milestone, unknown_task"
did = "called"

[[reuse]]
need = "load a flow's task store for a plan verb"
found = "tomlctl/src/plan/store.rs load_tasks"
did = "called"

[[reuse]]
need = "a milestone's launch step and its prefix"
found = "tomlctl/src/plan/checkpoint.rs implement_step; tomlctl/src/plan/stage.rs IMPLEMENT_PREFIX"
did = "called"

[[reuse]]
need = "a flow's folder under .implement-runs"
found = "tomlctl/src/plan/holders.rs run_dir"
did = "called"

[[tangential]]
kind = "debt"
area = "tomlctl/src"
summary = "an unknown key of a row or payload is still refused by inline code that names one key, in tasks/update.rs:385, backlog/seen.rs:178, backlog/add.rs:690, review/escalation.rs:237 and review/reproduce.rs:190"
why = "the same mistake reads differently by verb, and a row with two stray keys takes two tries to correct"
proposal = "take the words from `items::unknown_keys` where the verb's own ending allows it"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 94"
result = "fail"

[[checks]]
command = "! git grep --untracked -qE 'fn check_keys\\(' -- tomlctl/src/plan ':!tomlctl/src/plan/run_look.rs' ':!tomlctl/src/plan/gate/record.rs'"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast -E 'test(/^plan_duplicates::/) | test(/^plan_request::/) | test(plan::run_look) | test(plan::run_visual) | test(plan::request) | test(plan::records) | test(plan::run_report) | test(items::ndjson)'"
result = "pass"
```

## The one failing check

The task check's last call passed 13 checks and failed one: accept check 1, "a payload's keys are checked in one place". As stored it searches all of `tomlctl/src/plan`, and the only match left outside `run_look.rs` is `gate/record.rs`, whose copy the task's detail gives to task 78. Request Q8 asked for that file to be excluded. Its one item, c1, was ruled `granted`; the ruling says the whole-folder form goes on row 78 at the drain. The stored row still holds the old command, so the task check cannot exit 0 until the drain applies the change. The amended command, run by hand, passes.

## What changed

- `items/ndjson.rs`, `items/mod.rs`: `unknown_keys` holds the words, and `check_row_keys` refuses a row with them. One unknown key keeps today's words; several read ``unknown keys `x`, `y` ``, in the order given.
- `plan/run_look.rs`: `check_keys` takes its words from `unknown_keys`. `entries` and the non-empty `text` moved here from `run_visual.rs`; the reader where an absent key is empty is now `text_or_empty`. The milestone comes from `Store::milestone`.
- `plan/run_visual.rs`: its own `refusal`, `entries`, `text` and `optional_text` are gone, and the row, spec and milestone lookups call the store.
- `plan/request.rs`: its own `refusal`, `check_keys`, `entries`, `text`, `load_tasks` and step prefix are gone. `plan request add` for a task no row carries answers `not_found`, `no task <n> in the store`, where it was `validation`, `no task <n> in the task store`. A `rule` row's refusal keeps its line and kind, and takes the same new words.
- `plan/records.rs`: its own `refusal` and `check_keys` are gone, and the two `implement:` literals use `IMPLEMENT_PREFIX`. `plan handover set` with `blocks` reads the store through `load_tasks`, so a flow with neither store is refused for having no plan.
- `plan/run_report.rs`: the inline key check, the step prefix and the hand-built run folder are gone.
- `plan/run_duplicates.rs`, `tests/plan_duplicates.rs`: a row's stray keys come as one fault, not one per key. The loop over the note's TOML entry stays, since `run_note::strings`, in a file this task does not hold, names one key at a time.

Two tests named `a_refusal_names_every_unknown_key_*`, in `ndjson.rs` and `run_look.rs`, cover a row and a payload object. The hand-run selection was 88 tests, all passing.
