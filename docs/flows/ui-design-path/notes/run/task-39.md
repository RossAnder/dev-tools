Status: done — terminal fixture sizes declared in one file, capture JSON read by one helper

```toml run-note
files_touched = [
  "claude/skills/ui-capture/fixtures/tui-sizes.txt",
  "claude/skills/ui-capture/fixtures/capture.sh",
  "tomlctl/src/capture/mod.rs",
  "tomlctl/src/capture/shapes.rs",
  "tomlctl/tests/capture_check.rs",
]

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 39"
result = "pass"

[[checks]]
command = "bash claude/skills/ui-capture/fixtures/capture.sh --list"
result = "pass"

[[checks]]
command = "bash claude/skills/ui-capture/fixtures/capture.sh --out <scratch> --only tui-08 --only tui-01"
result = "pass"
```

## What changed

- `fixtures/tui-sizes.txt`: new, one `<name> <columns>x<rows>` line for each shipped grid.
- `fixtures/capture.sh`: `tui_size` reads that file. A grid with no declared size stops the script with exit 1 and a message naming the grid, while the states are listed, so `--list` stops on it too. That failure path was not exercised by a run.
- `tomlctl/src/capture/mod.rs`: `load_json` returns the value, absent, or the reason it cannot be read; `read_states` calls it.
- `tomlctl/src/capture/shapes.rs`: `read_json` calls `load_json`.
- `tomlctl/tests/capture_check.rs`: the shipped-grid test takes its states and sizes from `tui-sizes.txt`.
