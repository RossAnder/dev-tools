Status: done — the core group's gate run snapshot now masks the gate files' whole-second durations, the one value the failure could differ on

```toml run-note
files_touched = ["tomlctl/tests/output_options.rs"]

[[deviations]]
what = "Fixed the comparison in the test's snapshot rather than a cause in this milestone's code: gate run and gate run-list durations (DUR= in <id>.exit, \"duration_s\" in their JSON) are masked under the two gate fixture dirs, as the pid lines already were"
why = "The reproducer passed on arrival, before any edit. The milestone gate's failure (gate-A-0-1 c40) came from a run where the core group took 120 s under full-suite load, and the only per-run value gate run writes that the snapshot did not mask is the whole-second DUR in c1.exit. This milestone's one gate/run.rs change (the runs_root call in launch) fires only for a run dir under .implement-v2-runs, which the case's gate-run dir is not. Alternatives: leave the row failed as non-reproducing (the gate would flake again under the same load), or change run.rs to stop writing DUR (breaks the .exit form the verification poll and entry.sh read)"
means = "Fix the cause in what this milestone changed"

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 52"
result = "pass"
```

## What changed

- `tomlctl/tests/output_options.rs`: `snapshot` masks `DUR=<n>` and `"duration_s": <n>` in every file under `gate-run` and `gate-list-run`, beside the existing pid-line mask. No other write verb's files are affected, and the assertion that a failed `--get` leaves the same files as the plain write is otherwise unchanged.
- `tomlctl/src/gate/run.rs`: not edited. Its uncommitted change came from an earlier task (the runs root routing) and does not reach this case.

## Evidence

The task check passed before the edit (5 pass), so the failure did not reproduce on a quiet machine. The milestone gate's log `.implement-v2-runs/v2-soak-fixes/gate-A-0-1/c40.log` shows the core group running 120 s and failing on `gate run --run-dir gate-run --id c1 ... git check-ref-format refs/heads/main`. The base rerun passed it. Running that `gate run` twice by hand leaves only `c1.pid` (masked) and `c1.exit` reading `EXIT=0 DUR=0`. A loaded run that reaches one second writes `DUR=1`, so the two snapshots differ. I could not force that load to reproduce it. The diagnosis is an inference from the files the verb writes.

After the edit the task check passed: 4 pass, and 1 format fix applied to the test file by the check itself.
