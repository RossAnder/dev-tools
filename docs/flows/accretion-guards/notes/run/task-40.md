Status: done — a failed migration restores the local exclude file from the backup

```toml run-note
files_touched = ["xtask/src/migrate/apply.rs"]

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 40"
result = "pass"

[[checks]]
command = "cargo test --manifest-path xtask/Cargo.toml a_failed_run_in_local_mode"
result = "pass"
```

## What changed

`xtask/src/migrate/apply.rs`: when `migrate` returns an error, `apply` now copies the backed-up `.git/info/exclude` over the repository's and drops the "rewrote the local-mode block" line from `done`; a copy failure is appended to the error. A new helper `rewrote_exclude` holds that line's text. Added a test that fails a local-mode migration, checks the exclude text is unchanged, fixes the flow store and migrates on the rerun.

The reproduce-status accept check is run by the gate.
