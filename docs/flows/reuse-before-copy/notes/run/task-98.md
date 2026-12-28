Status: done — the text form of `plan duplicates` names `plan duplicates --for digest` when it refuses an output flag

```toml run-note
files_touched = ["tomlctl/src/output.rs", "tomlctl/tests/plan_duplicates.rs", "claude/skills/tomlctl/references/output-options.md"]

[[provides]]
symbol = "output::JSON_FORMS"
path = "tomlctl/src/output.rs"
use = "name a text command's JSON form in the refusal of an output flag"
changed = "a refused output flag on `plan duplicates` now ends with `; for JSON use` and `plan duplicates --for digest`"

[[reuse]]
need = "name the JSON form of a text command in a refusal"
found = "tomlctl/src/output.rs JSON_FORMS"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 98"
result = "pass"
```

## What changed

- `tomlctl/src/output.rs`: added the `plan duplicates` entry to `JSON_FORMS`. The other uncommitted change in this file (the `invalid` helper now imported from `errors`) was there before this task and is left as found.
- `tomlctl/tests/plan_duplicates.rs`: added `a_shaping_flag_on_the_text_form_names_the_json_form`. The other uncommitted change in this file (one expected message) was there before this task.
- `claude/skills/tomlctl/references/output-options.md`: the **Text output** paragraph lists `plan duplicates` and its JSON form.
