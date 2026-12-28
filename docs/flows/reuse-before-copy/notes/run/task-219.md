Status: done — both config readers leave glob trimming to path_glob

```toml run-note
files_touched = ["tomlctl/src/gates_config.rs", "tomlctl/src/design/mod.rs"]

[[reuse]]
need = "trim a config glob"
found = "tomlctl/src/generated.rs path_glob"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 219"
result = "pass"
```

## What changed

- `tomlctl/src/gates_config.rs`: `parse_gate` keeps the `paths` strings as written and `PathGlobs::new` trims them. The `reads_every_documented_key` assertion now expects the leading `./` of its fixture to be kept.
- `tomlctl/src/design/mod.rs`: `PathGlob::new` stores the character count of the parsed glob's own text, and `area_for` reads it, so a closing `/` no longer makes a glob count as longer.
