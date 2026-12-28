Status: done — `list.toml` is read and parsed in one function, and a bad file is refused in one line

```toml run-note
files_touched = ["tomlctl/src/gate/run_dir.rs"]

[[reuse]]
need = "a one-line TOML parse reason"
found = "tomlctl/src/io.rs parse_toml_reason"
did = "called"

[[reuse]]
need = "a validation refusal from its message alone"
found = "tomlctl/src/errors.rs refusal"
did = "called"

[[reuse]]
need = "a path as text with forward slashes"
found = "tomlctl/src/io.rs slashed_display"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 70"
result = "pass"
```

## What changed

`tomlctl/src/gate/run_dir.rs`:

- A private `list_table` reads and parses `<dir>/list.toml`; `read_list` and `read_header` call it. A file that is no TOML is refused as `<path>: <reason>`.
- The private `refusal` is gone in favour of `errors::refusal`.
- The report path written to `list.toml` goes through `io::slashed_display`.
- A new test, `a_list_file_that_is_no_toml_is_refused_in_one_line`, covers both readers. No existing test matched the old message.

The round-trip test builds its expected report path with its own separator replacement; it agrees with the helper and was left.
