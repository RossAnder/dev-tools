Status: done — the gate list and the gate record take a milestone's paths from one function

```toml run-note
files_touched = ["tomlctl/src/plan/gate/list.rs", "tomlctl/src/plan/gate/record.rs"]

[[provides]]
symbol = "gate::list::milestone_files"
path = "tomlctl/src/plan/gate/list.rs"
use = "every path a milestone's rows name in `files`, normalised, empty ones left out"
changed = ""

[[reuse]]
need = "gather the normalised paths a milestone's rows name"
found = "tomlctl/src/plan/gate/record.rs milestone_files"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 109"
result = "pass"
```

## What changed

- `tomlctl/src/plan/gate/list.rs`: `milestone_files` moved here from `record.rs`, visible to the `gate` module; `whitespace_round` calls it in place of its own query.
- `tomlctl/src/plan/gate/record.rs`: calls `list::milestone_files`; its copy of the function and the now unused `normal_path` import are gone.
