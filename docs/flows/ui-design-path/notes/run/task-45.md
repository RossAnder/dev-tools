Status: done — both stored pages are driven through one helper; the self-test and the amended accept check pass

```toml run-note
files_touched = ["claude/skills/ui-capture/fixtures/self-test.sh"]

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 45"
result = "fail"

[[checks]]
command = "test \"$(grep -c 'The renderer writes its working copies beside the page\\.$' claude/skills/ui-capture/fixtures/self-test.sh)\" -le 1 && test \"$(grep -c 'bash \"$RENDER\" --drive \"$SCRIPT_DIR/drive/' claude/skills/ui-capture/fixtures/self-test.sh)\" -le 1"
result = "pass"
```

## What changed

`claude/skills/ui-capture/fixtures/self-test.sh`: `drive_stored_page <name> <page> <script> <output>` sits after `expect_drive` and holds the copy step and its comment. `test_plan_page` and `test_specimens` call it, each with its own doc comment, page, script and expected text. `expect_drive` and `test_web` are unchanged.

The two failure messages now take the name from the helper's first argument: "no plan-page page to drive" / "no specimens page to drive", and "the <name> page does not answer as it should".

## Checks and request Q4

Request Q4, change to the first accept check (anchor the comment count to the whole line): `granted` by the orchestrator. The unanchored pattern also counts the comment in `test_web`.

The task check's last call exits 1 on that accept check alone, because it still runs the stored, unanchored command. The amended command, run by hand, exits 0. The task check's other entry, the self-test itself, passes.
