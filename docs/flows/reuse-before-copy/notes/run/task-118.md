Status: done — `json set`, `json unset` and their dry runs honour `--no-create`, and tests cover the stdin, `@<file>` and missing-file forms

```toml run-note
files_touched = ["tomlctl/src/json.rs", "tomlctl/tests/json.rs", "claude/skills/tomlctl/references/write.md"]

[[provides]]
symbol = "read_json_or_empty"
path = "tomlctl/src/json.rs"
use = "read a JSON file, a missing one as an empty object unless no_create"
changed = "takes no_create; `json set`, `json unset` and their dry runs now fail with not_found on a missing file under --no-create"

[[reuse]]
need = "refuse a missing file under --no-create in the json writers"
found = "tomlctl/src/json.rs read_json_or_empty"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 118"
result = "pass"
```

## What changed

- `tomlctl/src/json.rs`: `read_json_or_empty` takes `no_create` and passes the not-found error through when it is set. `mutate_json`, `dry_run_set` and `dry_run_unset` pass the flag, and the two doc comments say so.
- `tomlctl/tests/json.rs`: three tests, for `--json -` with `--json @<file>`, for `json unset` on a missing file, and for `--no-create` on a missing file across set, unset and both dry runs.
- `claude/skills/tomlctl/references/write.md`: the sentence that said `tomlctl json` is unchanged by auto-create now says what it does with a missing file, with and without `--no-create`.

The new tests were not run against the code as it was before this change.
