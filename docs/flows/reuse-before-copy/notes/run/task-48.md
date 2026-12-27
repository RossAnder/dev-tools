Status: done — the provides/reuse test compares whole entries and rereads the store after another write

```toml run-note
files_touched = ["tomlctl/tests/plan_run_records.rs"]

[[reuse]]
need = "rewrite the plan store after the notes are recorded"
found = "tomlctl plan run skip"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 48"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^plan_run_records::provides_and_reuse_entries/)'"
result = "pass"
```

## What changed

`tomlctl/tests/plan_run_records.rs`: the first `provides` entry of `BUILT_NOTE` now carries a non-empty `changed` and the first `reuse` entry a non-empty `why`. The test compares each recorded entry as a whole table, then runs `plan run skip` and asserts the attempt is unchanged after that rewrite of the store.
