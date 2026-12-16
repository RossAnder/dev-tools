Status: done — nextest_final skips interim `> ` notices

```toml run-note
files_touched = ["tomlctl/src/gate/runner/cargo.rs"]

[[checks]]
command = "tomlctl plan task-check --slug trustworthy-flow-runs --task 38"
result = "pass"
```

## What changed
tomlctl/src/gate/runner/cargo.rs: nextest_final ignores status lines whose bracket content begins with `>`; added test `an_interim_slow_notice_is_neither_passed_nor_failed`.
