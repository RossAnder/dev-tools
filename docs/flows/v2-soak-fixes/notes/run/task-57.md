Status: done — the output-options snapshot now masks gate run-list's pid, elapsed_s and total_s, and the core case passes

```toml run-note
files_touched = ["tomlctl/tests/output_options.rs"]

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 57"
result = "pass"
```

## What changed

`tomlctl/tests/output_options.rs`, `snapshot()`: the gate-run masking block, which already masked `DUR=`, `duration`/`duration_s` and the `.pid` file's digit lines, now also masks:

- `"total_s"` and `"elapsed_s"` values, folded into the existing duration regex (same `<s>` placeholder). `total_s` is in each `result.json` row; `elapsed_s` is the run's elapsed time at the top of `progress.json` (and in its `current` object while a command runs).
- `"pid": <n>` in JSON, a new `pid_key` regex, because `progress.json` records the runner's process id.

Both apply only under the gate run and gate list directories, like the existing masks. Every other byte still compares. `started_at` and `updated_at` were already covered by the datetime mask. `overrun` depends on elapsed time, but it appears only inside `current`, which is null once every command has ended, so it is left unmasked.

Reproducer: before the edit, the task check failed the core case with `gate run-list --run-dir gate-list-run: a failed --get on a write left different files than the plain write: ["gate-list-run\\progress.json"]`. After the edit it passes. The formatter's fix form reflowed the new regex lines (`fixed`).

The file already held uncommitted edits from earlier milestone B work: five added `plan progress` and `plan drain` cases in `cases()`. I left them in place.
