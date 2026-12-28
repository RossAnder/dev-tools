Status: done — both doc comments in convert.rs now name tests and files that exist

```toml run-note
files_touched = ["tomlctl/src/convert.rs"]

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 134"
result = "pass"
```

## What changed

`tomlctl/src/convert.rs`, comments only:

- The `DATE_KEYS` doc comment names `date_keys_roundtrip_as_toml_datetime` and `backlog_date_keys_coerce` only.
- The doc comment on `is_date_key` cites `items/mod.rs` for the parity test.
