Status: done — a duplicate entry with missing, empty or mistyped `copies` is now tested as refused

```toml run-note
files_touched = ["tomlctl/tests/plan_duplicates.rs"]

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 119"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(=plan_duplicates::record_refuses_a_faulty_block_entry)'"
result = "pass"
```

## What changed

`tomlctl/tests/plan_duplicates.rs`: `record_refuses_a_faulty_block_entry` now rewrites the note so entry 1 has no `copies`, entry 2 has an empty list and entry 3 has a string, and expects each to be refused with nothing stored.
