Status: done — a page named host.html is now rendered and measured

```toml run-note
files_touched = ["claude/skills/ui-capture/scripts/render.sh", "claude/skills/ui-capture/fixtures/faults/web/host.html"]

[[reuse]]
need = "a fault page the probe must report"
found = "claude/skills/ui-capture/fixtures/faults/web/text-over-text.html"
did = "followed"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 85"
result = "pass"

[[checks]]
command = "bash claude/skills/ui-capture/fixtures/self-test.sh"
result = "pass"
```

## What changed

- `claude/skills/ui-capture/scripts/render.sh`: in `open_page` the working copy of the page is named `$beside-page-<name>`, so it cannot be the host page `$beside-host.html` that `load_page` writes.
- `claude/skills/ui-capture/fixtures/faults/web/host.html`: new test page with one overlap fault, `#host | #status`.

The task check made before the edit failed both accept checks: the name was not there and the test page did not exist yet. After the edit it passed. The self-test compared 46 web pages and passed.
