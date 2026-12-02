Status: done — added plan handover reopen --help to the capabilities help-leaf list

```toml run-note
files_touched = ["tomlctl/tests/capabilities.rs"]

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-tests=fail -E 'test(/^capabilities::/)'"
result = "pass"

[[checks]]
command = "grep -q '\"plan\", \"handover\", \"reopen\", \"--help\"' tomlctl/tests/capabilities.rs"
result = "pass"
```

## What changed
tomlctl/tests/capabilities.rs: one entry `&["plan", "handover", "reopen", "--help"]` added after the `plan handover done` entry. 87 capabilities tests pass; rustfmt check clean.
