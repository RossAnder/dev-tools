Status: done — each pair of the specimen page starts with focus on Next

```toml run-note
files_touched = ["claude/skills/design-language/assets/specimens.html", "claude/skills/ui-capture/fixtures/drive/specimens.js"]

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 60"
result = "pass"

[[checks]]
command = "claude/skills/ui-capture/fixtures/self-test.sh, test_specimens only"
result = "pass"
```

## What changed

- `specimens.html`: focusing Next, with its comment, moved from `pick()` to the end of `showPicked()`, which `show()` also calls.
- `drive/specimens.js`: the second pair's key goes to `document.activeElement`.

The `test_specimens` run used a scratch copy of `self-test.sh` with the other test calls left out. The task check runs no command for this task; the milestone gate runs its accept check.
