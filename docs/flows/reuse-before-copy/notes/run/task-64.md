Status: done — the shared helpers each have one home and this task's files call them; two accept checks pass only in the scoped form granted in Q3

```toml run-note
files_touched = [
  "tomlctl/src/agents/schema.rs",
  "tomlctl/src/convert.rs",
  "tomlctl/src/errors.rs",
  "tomlctl/src/inputs.rs",
  "tomlctl/src/io.rs",
  "tomlctl/src/ledgers.rs",
  "tomlctl/src/output.rs",
  "tomlctl/src/payload.rs",
  "tomlctl/src/plan/critique.rs",
  "tomlctl/src/plan/drop.rs",
  "tomlctl/src/plan/duplicates.rs",
  "tomlctl/src/plan/milestone.rs",
  "tomlctl/src/plan/page.rs",
  "tomlctl/src/plan/run_duplicates.rs",
  "tomlctl/src/plan/run_look.rs",
  "tomlctl/src/plan/schema.rs",
  "tomlctl/src/plan/schema_request.rs",
  "tomlctl/src/plan/surface.rs",
  "tomlctl/src/review/store.rs",
  "tomlctl/src/tasks/add.rs",
  "tomlctl/src/tasks/dispatch.rs",
  "tomlctl/src/tasks/schema.rs",
  "tomlctl/src/time.rs",
]

[[deviations]]
what = "Moved further copies in this task's own files that the detail does not list: `raw_str`, `text` and a slashed path in review/store.rs, `str_or` in plan/schema.rs, the first-seen filters in agents/schema.rs, plan/milestone.rs, plan/run_look.rs and convert.rs, and the absolute-path test in plan/milestone.rs"
why = "The outcome says this task's files call the helpers, and the shared-code rule moves a copy in a held file in the same change. Leaving them for later rows was the alternative; it would have left `absolute_anywhere` without a caller until then."
means = ""

[[provides]]
symbol = "errors::refusal"
path = "tomlctl/src/errors.rs"
use = "a validation refusal that is its message alone, with no file or argument"
changed = ""

[[provides]]
symbol = "convert::distinct"
path = "tomlctl/src/convert.rs"
use = "drop repeats, keeping first-seen order"
changed = ""

[[provides]]
symbol = "convert::str_field"
path = "tomlctl/src/convert.rs"
use = "a row's text field from its table, empty when absent or no string"
changed = ""

[[provides]]
symbol = "convert::item_str"
path = "tomlctl/src/convert.rs"
use = "the same read for a row held as a TOML value"
changed = ""

[[provides]]
symbol = "time::as_date"
path = "tomlctl/src/time.rs"
use = "read a stored date or datetime, native or quoted"
changed = ""

[[provides]]
symbol = "io::slashed_display"
path = "tomlctl/src/io.rs"
use = "a path as text with forward slashes"
changed = ""

[[provides]]
symbol = "io::absolute_anywhere"
path = "tomlctl/src/io.rs"
use = "whether a stored path is absolute on any platform"
changed = ""

[[provides]]
symbol = "io::strip_bom"
path = "tomlctl/src/io.rs"
use = "text less one leading byte-order mark"
changed = ""

[[provides]]
symbol = "io::literal_or_file"
path = "tomlctl/src/io.rs"
use = "the value of a flag or its -file twin, as given"
changed = ""

[[provides]]
symbol = "io::read_json_arg, io::read_json_value_from_arg, io::read_ndjson_source"
path = "tomlctl/src/io.rs"
use = "read a JSON or NDJSON payload argument"
changed = "a payload file that opens with a byte-order mark is read, where it was refused"

[[provides]]
symbol = "plan::milestone::check_repo_path"
path = "tomlctl/src/plan/milestone.rs"
use = "refuse a path that is empty, absolute or climbs out of the repository"
changed = "a path such as `1:x`, whose second character is a colon after a non-letter, is no longer refused as absolute"

[[reuse]]
need = "a one-line validation refusal"
found = "tomlctl/src/plan/milestone.rs refuse"
did = "extended"

[[reuse]]
need = "read a stored date"
found = "tomlctl/src/tasks/schema.rs as_date"
did = "extended"

[[reuse]]
need = "show a path with forward slashes"
found = "tomlctl/src/io.rs slashed_display"
did = "extended"

[[reuse]]
need = "drop repeats in first-seen order"
found = "tomlctl/src/ledgers.rs unique"
did = "extended"

[[reuse]]
need = "read a row's text field"
found = "tomlctl/src/inputs.rs str_of"
did = "extended"

[[reuse]]
need = "whether a path is absolute on any platform"
found = "tomlctl/src/agents/transcript.rs is_absolute"
did = "extended"

[[reuse]]
need = "drop a leading byte-order mark"
found = "tomlctl/src/io.rs strip_flag_text"
did = "extended"

[[reuse]]
need = "a flag given as text or as a file"
found = "tomlctl/src/tasks/add.rs literal_or_file"
did = "extended"

[[reuse]]
need = "the paths of the backlog and inputs stores"
found = "tomlctl/src/layout.rs BACKLOG_STORE and INPUTS_STORE"
did = "called"

[[tangential]]
kind = "debt"
area = "tomlctl/src/agents/schema.rs"
summary = "The private `lf` at tomlctl/src/agents/schema.rs:626 has the same body as the shared `lf` in tomlctl/src/tasks/schema.rs"
why = "It is a second copy of the line-ending rule for stored text, and no finding of this task names it"
proposal = "Delete it and import `crate::tasks::schema::lf`"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 64"
result = "fail"

[[checks]]
command = "! git grep --untracked -qE 'fn (refuse|refusal|invalid|refused)\\(m(essage|sg): ' -- tomlctl/src/inputs.rs tomlctl/src/output.rs tomlctl/src/plan/milestone.rs tomlctl/src/plan/critique.rs tomlctl/src/plan/drop.rs tomlctl/src/plan/duplicates.rs tomlctl/src/plan/page.rs tomlctl/src/plan/run_duplicates.rs tomlctl/src/plan/run_look.rs tomlctl/src/plan/surface.rs tomlctl/src/tasks/dispatch.rs"
result = "pass"

[[checks]]
command = "! git grep --untracked -qE 'fn (unique|dedupe|dedup_keep_order)\\(' -- tomlctl/src/inputs.rs tomlctl/src/ledgers.rs"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --lib -E 'test(/^(convert|inputs|ledgers|io|payload|time)::tests/) + test(/^(agents|review|tasks|plan)::.*(schema|store|milestone|run_look|request|dispatch).*::tests/)'"
result = "pass"
```

## The task check still exits 1

Its last call had 28 passes and 2 failures. The two are the accept checks that search all of
`tomlctl/src` for private refusals and for first-seen filters. What they still find, 21 refusals and 2
filters, is in files of later rows that wait on this one. None is in a file of this task.

Request `Q3` asked for both checks to be scoped to this task's files. Both changes were **granted**. The
stored spec did not yet hold the scoped forms when the task check last ran, so it ran the old ones. The
scoped forms were run by hand and pass. The ruling puts the whole-tree forms on a later row.

## What changed

- `errors.rs`: `refusal`. `inputs.rs` and `output.rs` import it as `invalid`; the plan modules and
  `tasks/dispatch.rs` as `refuse`, so their calls read as before. `payload.rs` keeps its own `refuse`,
  which takes a path.
- `convert.rs`: `distinct`, `str_field` and `item_str`, with tests.
- `time.rs`: `as_date`, moved from `tasks/schema.rs`; the copies in `agents/schema.rs` and
  `review/store.rs` are gone.
- `io.rs`: `strip_bom`, `absolute_anywhere` and `literal_or_file` are new here, and `slashed_display` is
  visible to the crate. JSON `@file` and NDJSON file payloads drop a leading byte-order mark. JSON piped
  through stdin is unchanged.
- `inputs.rs` and `ledgers.rs`: the store paths come from `layout.rs`.
- `plan/run_look.rs`: its own `distinct`, which also trims and drops blanks, is now `told` over the
  shared one.

## For later rows

- `item_str` has no caller outside tests yet, so clippy warns that it is unused until a backlog row calls it.
- The copies in `review/store.rs` that the row holding it was to move are already moved.
- `backlog/dispatch.rs` still has its own `literal_or_file`, identical to the one now in `io.rs`.

The tests run by hand, 296 in all, cover the touched modules' unit tests. The integration tests were not
run; the milestone's gate runs them.
