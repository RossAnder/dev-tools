Status: done — each test file writes a file, and judges a round, by one helper

```toml run-note
files_touched = ["tomlctl/tests/plan_critique.rs", "tomlctl/tests/plan_page.rs"]

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 44"
result = "pass"
```

## What changed

- `tomlctl/tests/plan_critique.rs`: a free function `write_under` writes a file; `Rig::write` and `PairRig::write` call it.
- `tomlctl/tests/plan_page.rs`: `Rig::judge` takes a second note, used for a reading that lacks a candidate the first names, and returns what `open` printed. The directions test judges through it, with the smaller reading's note as the constant `UNSEEN`. This also makes that test assert that `read` left no note unread. The task check applied the formatter to this file.
