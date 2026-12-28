Status: done — `backlog add --json` and `add-many` read text and list fields through `Given::from_json` and `settled`, so they drop the blanks the flags drop

```toml run-note
files_touched = ["tomlctl/src/backlog/add.rs", "tomlctl/src/backlog/fields.rs", "tomlctl/tests/backlog_write.rs"]

[[provides]]
symbol = "backlog::fields::Given::from_json, backlog::fields::Given::settled"
path = "tomlctl/src/backlog/fields.rs"
use = "read a text or list field's value from JSON, then clear a blank one and trim list entries"
changed = ""

[[provides]]
symbol = "backlog::fields::Given::into_text, backlog::fields::Given::into_list"
path = "tomlctl/src/backlog/fields.rs"
use = "take the text, or the entries, out of what a field was given"
changed = ""

[[provides]]
symbol = "backlog add --json and add-many payload reading"
path = "tomlctl/src/backlog/add.rs"
use = "read a whole-item payload as a capture"
changed = "blank text and blank list entries are dropped and list entries trimmed; a wrong type is refused in the words of `edit --ndjson`"

[[reuse]]
need = "read a payload's text or list field"
found = "tomlctl/src/backlog/fields.rs Given::from_json and Given::settled"
did = "called"

[[reuse]]
need = "take the text or the list out of a Given"
found = "tomlctl/src/backlog/fields.rs Content::take_text and Content::take_list"
did = "extended"

[[reuse]]
need = "turn a Given into the stored TOML value"
found = "tomlctl/src/backlog/add.rs stored_fields"
did = "extended"

[[tangential]]
kind = "debt"
area = "tomlctl/src/backlog/add.rs"
summary = "add.rs keeps a private `is_not_found`, called by `preview_doc`, beside `io::is_not_found` in tomlctl/src/io.rs"
why = "The same question about an error is answered in two places"
proposal = "Call `io::is_not_found` from `preview_doc` and delete the private one"

[[tangential]]
kind = "debt"
area = "tomlctl/src/items/ndjson.rs"
summary = "`row_string` and `row_strings` read a JSON text or list with the same rules and messages as `Given::from_json` in tomlctl/src/backlog/fields.rs"
why = "The wording of a wrong-type refusal is written twice, so a change to one can miss the other"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 73"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^backlog::add::tests::/) or test(/^backlog::fields::/)'"
result = "pass"
```

## What changed

- `tomlctl/src/backlog/fields.rs`: `Given::from_json` and `Given::settled` are visible to the backlog module. The matches inside `Content::take_text` and `take_list` moved to `Given::into_text` and `into_list`, which the payload reader also calls. No present user sees a difference.
- `tomlctl/src/backlog/add.rs`: `text_value`, `list_value`, `string_of`, `strings_of` and `wrong_shape` are gone. One `payload_given` calls the field table's readers for every text and list field, and `stored_value` is the one step from a `Given` to a stored value, shared with the flag form.
- `tomlctl/tests/backlog_write.rs`: `a_payload_and_the_flags_store_the_same_blank_values` compares the whole row stored by the flags, by `add --json` and by `add-many`.

## What a payload's writer sees changed

- Blank tags, evidence, problem, origin, flow, base_sha and every other text or list field are dropped. A blank `base_sha` therefore no longer beats `--auto-base-sha`.
- A blank `status` counts as absent, so the row is `open`.
- A blank `related` entry, or a `duplicate_of` or `supersedes` of spaces only, is dropped where it was refused as an unknown id. The `--related` flag does not go through these readers and still refuses a blank id.
- A non-string list entry is refused as "`tags` holds a non-string entry (number)", the wording `edit --ndjson` uses. The unit test `a_payload_value_of_the_wrong_shape_is_refused_by_field` accepts that wording.
- A date that is not a string is refused as "must be a TOML date or datetime, got 20260901" rather than "must be a string". Which dates are accepted has not changed; blank dates of spaces only are still refused.
