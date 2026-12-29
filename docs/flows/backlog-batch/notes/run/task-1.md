Status: done — the three planted pairs are now `pairs/13`, `14` and `15`, and no path a critic is given names a fault

```toml run-note
files_touched = [
  "claude/skills/ui-critique/pairs/",
  "claude/skills/ui-critique/references/test-set.md",
  "claude/skills/ui-capture/fixtures/self-test.sh",
  "docs/flows/ui-design-path/design/records.md",
]

[[provides]]
symbol = "broken_side"
path = "claude/skills/ui-capture/fixtures/self-test.sh"
use = "print the side of a test pair that answers.toml plants a break in, or nothing for an unplanted pair"
changed = ""

[[reuse]]
need = "tell a planted pair by its [[break]] entry and read the broken side"
found = "claude/skills/ui-capture/fixtures/self-test.sh the awk in test_pairs that reads the broken side"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug backlog-batch --task 1"
result = "pass"
```

## What changed

- `claude/skills/ui-critique/pairs/`: `breaks/1`, `breaks/2` and `breaks/3` moved with `mv` to `13`, `14` and `15`, and `breaks` removed. In `answers.toml` only the three `[[break]]` `pair` values changed. `draw.sh` uses one glob, and its header no longer names the old folders.
- `claude/skills/ui-capture/fixtures/self-test.sh`: the awk that reads the broken side is now `broken_side`, which `test_pairs` and `test_answers` both ask. It reads `[[break]]` tables only. The fault kinds are keyed on 13, 14 and 15.
- `claude/skills/ui-critique/references/test-set.md`: names the new folders, and the paragraph on the folder name giving the fault away is gone.
- `docs/flows/ui-design-path/design/records.md`: the test-pair section and its example use the new names.

The self-test was not run by hand: its accept check is run by the gate.
