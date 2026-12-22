Status: done — folder entries now touch globs whose brace group holds a `/`

```toml run-note
files_touched = ["tomlctl/src/generated.rs"]

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 36"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- generated::tests"
result = "pass"
```

## What changed

`tomlctl/src/generated.rs`: `PathGlobs::new` still builds `set` from the globs as written, and now
fills `globs` through `expand_braces`, which expands every brace group holding a `/`, nested groups
included, and leaves classes, backslash escapes and in-segment groups alone. The doc comment on
`globs` says so. Added the test `folder_entry_above_a_braced_input_touches_its_generator`.
