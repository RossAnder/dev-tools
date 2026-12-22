Status: done — pi-harness.md now names pi/models.json

```toml run-note
files_touched = ["docs/design/pi-harness.md"]

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 61"
result = "pass"
```

## What changed

`docs/design/pi-harness.md`: the frontmatter-mapping bullet for `model:` / `effort:` now names `pi/models.json` instead of `pi/models.toml`. `pi/models.json` is the file present in `pi/`.

The task check exited 0 and ran no check, since no gate has a files form covering this file and the task owns no accept check. The accept check is run by the gate.
