Status: done — bumped tomlctl to 0.31.0 and registered the 17 new capability names

```toml run-note
files_touched = ["tomlctl/Cargo.toml", "Cargo.lock", "tomlctl/src/cli/types/mod.rs", "tomlctl/tests/capabilities.rs", "tomlctl/README.md"]

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 35"
result = "pass"
```

## What changed

- `tomlctl/Cargo.toml` and `Cargo.lock`: version 0.30.0 to 0.31.0.
- `tomlctl/src/cli/types/mod.rs`: 17 names appended to FEATURES.
- `tomlctl/tests/capabilities.rs`: expected list extended, version pin set to 0.31.0.
- `tomlctl/README.md`: sample output version, the feature list in the sample, and one table row per new name (CRLF kept).

The README descriptions are my wording from the task's names and intent, so a later task may sharpen them.
