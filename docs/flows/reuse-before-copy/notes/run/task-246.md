Status: done — `FINISH_OUTCOMES` is built from the `RunOutcome` variants

```toml run-note
files_touched = ["tomlctl/src/plan/schema.rs", "tomlctl/src/plan/records.rs"]

[[provides]]
symbol = "vocabulary! as_str"
path = "tomlctl/src/plan/schema.rs"
use = "name a variant's word in a const context"
changed = "as_str is now a const fn on every vocabulary enum"

[[reuse]]
need = "the word of each run outcome as a constant"
found = "tomlctl/src/plan/schema.rs RunOutcome::as_str"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 246"
result = "pass"
```

## What changed

- `tomlctl/src/plan/schema.rs`: `as_str` in the `vocabulary!` macro is a `const fn`.
- `tomlctl/src/plan/records.rs`: `FINISH_OUTCOMES` lists `RunOutcome::Ok`, `Errors`, `Stopped` and `Failed` through `as_str()`, in the same order as before.
