Status: done — the secret scan covers the committed design files, a local clone's close names them, and both scripts are listed

```toml run-note
files_touched = ["claude/skills/plan-engine/references/approve.md", "claude/skills/ui-capture/SKILL.md"]

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 51"
result = "pass"
```

## What changed

- `claude/skills/plan-engine/references/approve.md`: step 2 scans the design files the first commit takes beside the flow folder, with the scan pattern unchanged; step 4 says a `local` clone leaves the design files uncommitted and names them at the close; step 7 names each design file still to be committed.
- `claude/skills/ui-capture/SKILL.md`: the References table has rows for `scripts/qml-test.sh` and `scripts/save-patch.sh`.

Both files already held uncommitted edits from earlier tasks, which are left as they were.
