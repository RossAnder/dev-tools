Status: done — `stamp_of` now builds its stamp from `tomlctl::utc_text`

```toml run-note
files_touched = ["xtask/src/migrate/apply.rs"]

[[reuse]]
need = "a UTC calendar date and time from seconds since the epoch"
found = "tomlctl/src/lib.rs utc_text"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 136"
result = "pass"

[[checks]]
command = "cargo test --manifest-path xtask/Cargo.toml the_stamp_is_a_sortable_utc_time"
result = "pass"
```

## What changed

`xtask/src/migrate/apply.rs`: the body of `stamp_of` is now `tomlctl::utc_text(secs)` with `-` and `:` removed, and the hand-written days-to-civil arithmetic is gone. The signature, `utc_stamp` and the test are unchanged.
