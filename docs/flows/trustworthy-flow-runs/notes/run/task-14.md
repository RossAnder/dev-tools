Status: done — Linux gate run records the session leader's start time; reap and the relaunch check skip a session whose leader's start differs

```toml run-note
files_touched = ["tomlctl/src/gate/os_unix.rs", "tomlctl/src/gate/run.rs", "tomlctl/src/gate/reap.rs", "claude/skills/tomlctl/references/gate.md", "tomlctl/tests/gate_reap.rs"]

[[deviations]]
what = "A recorded start time whose leader's stat cannot be read is treated as still the gate's session on Linux, not skipped; it is skipped only where there is no /proc"
why = "On Linux a pid in use as a live session's id is never reallocated, so an unreadable leader means either the gate's own orphaned members still hold the id or nothing is left. Skipping literally, as D12 words it, would stop reap ending the background children of a crashed gate whose command leader had exited, which reap ends today. The outcome (never signal a session the gate did not start) holds either way."
means = "D12: reap skips a recorded session whose leader's start time differs or cannot be read"

[[deviations]]
what = "The start time is appended by the parent right after spawn returns, not written by the child in pre_exec"
why = "pre_exec may only call async-signal-safe functions on pre-built buffers; reading and parsing /proc there is not that. The start time is set at fork and unchanged by exec, so the parent reads the same value. A reap in the brief window before the line lands, or after a failed append, sees a two-line file and keeps today's behaviour; the append never fails the launch, which would leave the command running unwatched."
means = "detail: record the session leader's start time in the pid file"

[[deviations]]
what = "Also applied the check to gate run's own still-running refusal (live_run)"
why = "Without it a relaunch of the same id would be refused because an unrelated session reused the recorded pid; run.rs is in the task's files and the helper is shared"
means = ""

[[checks]]
command = "tomlctl plan task-check --slug trustworthy-flow-runs --task 14"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^gate_reap::/) | test(/start_from_stat/)'"
result = "pass"
```

## What changed

- `tomlctl/src/gate/os_unix.rs`: after `spawn`, the parent appends the leader's start time (field 22 of `/proc/<sid>/stat`, ticks since boot) as the pid file's third line. New `leader_start`, `start_from_stat` (parses after the last `)`), and `same_session(tag, recorded)`: no third line means the old behaviour; a start that differs means skip; an unreadable leader means the session is still the gate's on Linux and is skipped elsewhere. Unit test for the stat parse.
- `tomlctl/src/gate/run.rs`: `is_recorded_container(pid_text, tag)`, `cfg(unix)` only, which always answers true on Windows, so Windows is unchanged. `live_run` uses it.
- `tomlctl/src/gate/reap.rs`: the per-id loop moved into `reap_dir(dir, grace)` so it can be tested; a pid file failing `is_recorded_container` is skipped and left unmarked, the same as a foreign tag. Added the accept test `reap_skips_a_session_whose_leader_started_later`: it spawns a real session through `os::spawn`, rewrites the recorded start to one tick earlier, checks the reap leaves the session running and unmarked, then restores the start and checks it is reaped. The body is Linux-only, so the filter still finds the test on other platforms.
- `claude/skills/tomlctl/references/gate.md`: the gate run section now describes the third line, and the gate reap section describes the skip rule and how an old pid file is handled.
- `tomlctl/tests/gate_reap.rs` (granted by request Q1): the pid-file shape assertion expects 3 lines on Linux and checks that the third one is an integer.

macOS: it has no `/proc`, so no start time is written and reap behaves as before. The `ps -o lstart=` route was not taken: it has seconds resolution, and its output depends on the locale.

Request Q1: path `tomlctl/tests/gate_reap.rs` was granted, and the `files` change was granted.
