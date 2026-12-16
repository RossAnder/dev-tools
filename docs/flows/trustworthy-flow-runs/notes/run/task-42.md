Status: done — added same_session and live_run tests

```toml run-note
files_touched = ["tomlctl/src/gate/run.rs", "tomlctl/src/gate/os_unix.rs"]

[[checks]]
command = "tomlctl plan task-check --slug trustworthy-flow-runs --task 42"
result = "pass"
```

## What changed
- os_unix.rs: test `same_session_reads_the_recorded_start`.
- run.rs: new tests module with Linux-only `live_run_ignores_a_session_whose_leader_started_later`.
