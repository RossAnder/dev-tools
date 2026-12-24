Status: done — QML tests start through one script, and the test pairs are listed in one place

```toml run-note
files_touched = [
  "claude/skills/ui-capture/scripts/qml-test.sh",
  "claude/skills/ui-critique/pairs/draw.sh",
  "claude/skills/ui-capture/fixtures/self-test.sh",
  ".gitattributes",
]

[[tangential]]
kind = "debt"
area = "claude/skills/ui-capture/SKILL.md"
summary = "The References table does not list scripts/qml-test.sh"
why = "A project writing a QML capture command would not find the script that runs QML without a display"
proposal = "Add a row: scripts/qml-test.sh, read when running a QML test or capture without a display"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 48"
result = "pass"

[[checks]]
command = "UI_CAPTURE_SKIP_QML=1 bash claude/skills/ui-capture/fixtures/self-test.sh"
result = "pass"
```

## What changed

- `claude/skills/ui-capture/scripts/qml-test.sh` (new) finds `qmltestrunner` and starts it offscreen, with no
  platform theme and a scale factor of 1. Output and exit code are the runner's own. A missing runner exits 200
  and bad usage 201. The runner's code is its number of failed tests: a file with 300 failing tests gave 127, so
  200 cannot be mistaken for a test result.
- `claude/skills/ui-critique/pairs/draw.sh` has `--list`, and one function, `read_pair`, reads the state and size
  for both listing and drawing. QML sides are drawn through `qml-test.sh`. Naming a pair that does not exist still
  exits 1, and the message now names the pair.
- `claude/skills/ui-capture/fixtures/self-test.sh` runs the QML walker tests through `qml-test.sh`. `test_pairs`
  takes the pair from `--list`; it has no use for the state. `test_answers` takes the pair and state from it, and
  still reads job and shows from the brief. The walker tests now also run at a scale factor of 1.
- `.gitattributes` pins `claude/skills/*/pairs/**` to LF, with the comment above it extended.

## Also checked by hand

- Pairs 03 and 05 drawn to a scratch folder match their stored captures byte for byte, and no file under `pairs/`
  other than `draw.sh` changed.
- With the runner's fallback folder changed in a scratch copy of the script, it printed its message and exited 200.
  The self-test's own branch for 200 was not run, since the runner is installed on this machine.
