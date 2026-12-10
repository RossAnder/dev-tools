Status: done — expected_s now renders through view::fmt::duration and a fixture entry plus test cover it

```toml run-note
files_touched = ["glimpse/src/view/task_spec.rs", "glimpse/tests/fixtures/snapshot.json"]

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 76"
result = "pass"

[[checks]]
command = "cargo test --manifest-path glimpse/Cargo.toml --bin glimpse -- task_spec"
result = "pass"
```

## What changed

- task_spec.rs: imports `crate::view::fmt::duration` and renders an accept's expected_s through it. The test asserts the entry with `expected_s` shows `expected 30m00s` before `probe`, and the entry without the key shows no `expected`.
- snapshot.json: `"expected_s": 1800` on the second accept entry of task 6.

The finding text asks for `expected 1800s`, but with the helper change 1800 s renders as `30m00s`, so the assertion uses that.
