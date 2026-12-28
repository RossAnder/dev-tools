Status: done — `gate rerun` reads its ids file with `run_dir::parse_ids`

```toml run-note
files_touched = ["tomlctl/src/gate/extract.rs", "tomlctl/tests/gate_runner.rs"]

[[reuse]]
need = "read a test id file, skipping blank lines"
found = "tomlctl/src/gate/run_dir.rs parse_ids"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 69"
result = "pass"
```

## What changed

- `tomlctl/src/gate/extract.rs`: `rerun` reads the ids file as bytes and takes the ids from `parse_ids`; its own line filter is gone. A line of spaces is no longer a test id. An ids file that is not valid UTF-8 is now decoded lossily, as `parse_ids` does for every id file, where the verb used to fail with a read error.
- `tomlctl/tests/gate_runner.rs`: new test `rerun_skips_a_line_of_spaces`, the name the task's accept check selects.
