Status: done — a second `gate run` with a live run's dir and id now refuses before touching any file

```toml run-note
files_touched = ["tomlctl/src/gate/run.rs", "tomlctl/src/gate/os_windows.rs", "tomlctl/src/gate/os_unix.rs"]

[[deviations]]
what = "The refusal's message is built in run.rs with a per-platform noun (`os::CONTAINER`, `job` or `session`) instead of reusing the Windows spawn's string verbatim"
why = "The same refusal now fires on POSIX, where the pid file names a session id, not a job; the Windows wording is unchanged apart from the noun coming from a constant"
means = "refuse with the existing Validation message"

[[deviations]]
what = "The spawn error arm also skips writing NOT_STARTED when `os::is_running(&name)` holds"
why = "Closes the narrow window where a run of the same id creates its job after the pre-check: Windows spawn then refuses with ALREADY_EXISTS and would otherwise still write EXIT=127 over that live run. On POSIX the job name never parses as a session id, so genuine spawn failures keep writing 127 as before"
means = ""

[[checks]]
command = "rustfmt --edition 2024 --check tomlctl/src/gate/run.rs tomlctl/src/gate/os_windows.rs tomlctl/src/gate/os_unix.rs (one call each)"
result = "pass"

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml"
result = "pass"

[[checks]]
command = "tomlctl review reproduce-status --flow v2-run-loop --milestone apply-1 --slug v2-run-loop --expect gone"
result = "not-run"
```

## What changed

- `tomlctl/src/gate/run.rs`: before removing any stale `<id>.exit` / `<id>.reaped`, `live_run` reads `<id>.pid`; when it exists, neither `.exit` nor `.reaped` does, and its second line is a valid tag that `os::is_running` reports alive, `run` returns the Validation "still running ... end it with `tomlctl gate reap` first" error and writes nothing. Only then are stale files removed and the command spawned. NOT_STARTED is still written for genuine spawn failures; the spawn error arm skips it only when a job of this run's name exists (the race after the pre-check).
- `tomlctl/src/gate/os_windows.rs`: `is_running(tag)` opens the named job with `JOB_OBJECT_QUERY`; it reads as gone only on `ERROR_FILE_NOT_FOUND` (the same proof `end_recorded` uses), anything else counts as running. Adds `CONTAINER = "job"`.
- `tomlctl/src/gate/os_unix.rs`: `is_running(tag)` parses the session id and asks `session_alive`. Adds `CONTAINER = "session"`.

Clippy ran on Windows only, so the unix module was checked for format and by reading, not compiled; the gate's build covers it no further on this machine either. The reproduce check is the gate's (`Run by: gate`).
