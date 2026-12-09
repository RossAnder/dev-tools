Status: done — the core group's snapshot now masks the whole-second duration gate run-list writes into blocks.txt, the one per-run value left unmasked

```toml run-note
files_touched = ["tomlctl/tests/output_options.rs"]

[[deviations]]
what = "Left tomlctl/src/gate/run_list.rs unedited; the fix is a widened duration mask in the test's snapshot plus a failure message naming the differing paths"
why = "Running the case's two writes by hand (plain, then --get definitely_absent_field) and diffing the two run dirs showed only per-run values differing: c1.pid (already masked), the run dir's own path in result.json and blocks.txt (masked as <root> in the test), and nothing else on a quiet machine. The one value that can still differ under load is blocks.txt's `duration: N` (and `duration_s: N` on a failed block), which the mask from the earlier task missed because it only matched `DUR=` and the quoted JSON key. No file-set or content difference exists, so there was no run-list defect to fix."
means = "file list names tomlctl/src/gate/run_list.rs as edit"

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 55"
result = "pass"
```

## What changed

- `tomlctl/tests/output_options.rs`, `snapshot`: the duration mask under `gate-run` and `gate-list-run` now matches `DUR=`, `"duration_s":`, `duration:` and `duration_s:`. The pid-line mask and every other assertion are unchanged, and the mask applies only under the two gate fixture dirs.
- `tomlctl/tests/output_options.rs`, `check`: the "a failed --get on a write left different files" failure now lists the relative paths whose masked bytes differ, or that exist on only one side, so a future flake names its cause.

## Evidence

The gate log `.implement-v2-runs/v2-soak-fixes/gate-A-1-2/c58.log` shows the core group taking 131 s under full-suite load and failing on `gate run-list --run-dir gate-list-run`; the rerun log shows the same assertion. The task check passed before any edit (5 pass), so the failure does not reproduce on a quiet machine. A hand run of `target/debug/tomlctl gate run-list` in two scratch copies of the fixture's run dir (list.toml with `c1 = true`, c1.sh `exit 0`), one plain and one with `--get definitely_absent_field`, left the same file set (blocks.txt, c1.exit, c1.log, c1.log.ids, c1.log.passed, c1.pid, c1.sh, list.toml, result.json). The only differing bytes were the pid file and the run dir's own path. blocks.txt writes `duration: 0`, which reads `duration: 1` once a loaded command crosses a second, and the old mask did not cover it. I could not force that load, so the diagnosis is inferred from the bytes the verb writes. The task check passed after the edit.
