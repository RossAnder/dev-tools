Status: done — gate run-list writes result.json, blocks.txt and progress.json from before the first command and after each one ends, with a run state and a tree digest for each row

```toml run-note
files_touched = ["tomlctl/src/gate/run_list.rs", "tomlctl/src/gate/run_dir.rs", "tomlctl/tests/gate_run_list.rs", "claude/skills/tomlctl/references/gate.md", "tomlctl/src/flow/tracking.rs", "tomlctl/src/plan/gate/run_dir.rs"]

[[deviations]]
what = "tomlctl/src/gate/run.rs is unchanged. The heartbeat goes through the closure that launch() already polls every 50 ms, which run_list now passes as `heartbeat(); stop::requested()`"
why = "launch's poll closure was already the hook the detail names, so run.rs needed no edit. The other choice was a new launch parameter, which would mean more surface and the same behaviour"
means = "files: tomlctl/src/gate/run.rs edit"

[[deviations]]
what = "Edited two files outside the task's files, both granted by request Q5: PATTERNS in flow/tracking.rs is now pub(crate), and plan/gate/run_dir.rs's ListEntry literal gains `expected_s: None`"
why = "the tree digest has to leave out the same roots as the exclude block, which D7 puts in flow::tracking, and the new ListEntry field broke the one exhaustive literal"
means = "constraint: touch no file outside this task's files"

[[deviations]]
what = "The progress feed is written on a best-effort basis: a failed progress.json write is ignored. A failed result.json or blocks.txt write still fails the run"
why = "a display holding progress.json open must never fail a gate. This matches the milestone feed's rule in design/progress.md"
means = ""

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 17"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- gate::run_list::tests gate::run_dir::tests"
result = "pass"
```

## What changed

- `tomlctl/src/gate/run_dir.rs`
  - New `RunState` enum (`running`, `done`, `stopped`). `RunListResult.state` holds it and is written as the top-level `state` in `result.json`. A file written before this key existed reads as `done`.
  - New `CommandResult.tree` field, written as `tree`.
  - New `ListEntry.expected_s` field, read from and written to `list.toml`.
  - `result.json` is now written through `crate::io::atomic_write`, which retries the rename.
  - The round-trip tests cover the new keys.
- `tomlctl/src/gate/run_list.rs`
  - Before any command runs, `result.json` and `blocks.txt` are written with every row `not_run`/`stopped` (`skip` for a placeholder) and `state` set to `running`. All three files are rewritten atomically after each command ends, and the final write sets `state` to `done`, or `stopped` when a stop was asked for.
  - New `pub(crate) fn tree_digest(at, run_dir)`, for task 18's resume to reuse. It takes the sha256 of `HEAD` plus the content digest of every modified or untracked file, leaving out the run directory and every `flow::tracking::PATTERNS` root whatever the tracking mode. It is taken once a row's outcome is final, after any fix. `dirty_files` now shares its git listing.
  - New `Progress` type that writes `progress.json` in the shape `design/progress.md` gives. It is written on command start, on each phase change (`lock`, `run`, `retry`, `rerun`, `fix`) and on command end, plus a 5 s heartbeat from the launch poll closure and from the build-lock wait loop. `current.expected_s` and `commands[].expected_s` come from `list.toml`, and `overrun` is true once `elapsed_s` exceeds 1.5 × `expected_s`. `credited_from` is always null until resume lands. `counts.pending` counts the running command too.
  - `blocks.txt` and the rerun script are written atomically.
- `tomlctl/tests/gate_run_list.rs`: two new tests.
  - `killed_…` kills the runner while its third command runs. It checks that c1 and c2 are recorded `pass`, that c3 and c4 are `not_run` `stopped`, that `state` is still `running`, and that `blocks.txt` ends with a `not_run:` line. With git present, the two passes carry the same 64-hex `tree`.
  - `progress_…` checks an overrun heartbeat mid-command and the final `done` feed.
- `claude/skills/tomlctl/references/gate.md`: documents the `expected_s` list key, the `state` and `tree` keys of `result.json`, the write-as-it-goes behaviour and the `progress.json` keys.

Request Q5: both paths were granted, `tomlctl/src/flow/tracking.rs` (p1) and `tomlctl/src/plan/gate/run_dir.rs` (p2).

The first task-check call fixed formatting in three files and reported `cli::dispatch::tests` `not_run` because it was waiting for the build lock. The second call passed all 7 checks.
