Status: done — one base64 encoder in convert.rs, exported by the library and called by glimpse

```toml run-note
files_touched = ["tomlctl/src/convert.rs", "tomlctl/src/lib.rs", "tomlctl/src/plan/page.rs", "glimpse/src/clipboard.rs"]

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 14"
result = "pass"
```

## What changed

- `tomlctl/src/convert.rs`: `base64` and its vector test moved here from `page.rs`, with the `foobar` vector added; the module header lists it.
- `tomlctl/src/lib.rs`: a public `base64` wrapper over `convert::base64`. The `precedent_path` wrapper already in the uncommitted tree is not this task's and is left as found.
- `tomlctl/src/plan/page.rs`: the private encoder and its test removed; imports `base64` from `convert`.
- `glimpse/src/clipboard.rs`: the private encoder, `ALPHABET` and the vector test removed; `osc52` calls `tomlctl::base64`. The escape-sequence test stays.

## Checks

The task check exited 0, but three of its commands (the clippy form, the narrow check and the encoder and clipboard test accept check) were reported `noise`: the crate did not compile because `tomlctl/src/plan/schema.rs` imports a `schema_duplicates` module that another task had not yet written. So this task's code has not been compiled or tested yet; the run before the milestone gate covers it.
