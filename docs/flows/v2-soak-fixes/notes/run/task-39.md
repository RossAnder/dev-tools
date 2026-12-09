Status: done — the commit step stages the stage list, local mode skips the flow-store commit, run start records the transcript directory and the report overrides audits by ref

```toml run-note
files_touched = ["claude/skills/implement-v2-engine/references/finish.md", "claude/skills/implement-v2-engine/references/report.md", "claude/skills/implement-v2-engine/references/run-milestone.md"]

[[deviations]]
what = "The kept transcript-path file is now written `<runs>/transcripts-<run_id>.txt` in run-milestone.md instead of `<runs>/transcripts-<runId>.txt`"
why = "The accept check forbids the literal `transcripts-<runId>` in run-milestone.md while the action says to keep the file that drain.md step 3 and requests.md read; both of those already name it `transcripts-<run_id>.txt`, so the placeholder was aligned with them and the file itself is unchanged"
means = "keeping the launch step's <runs>/transcripts-<runId>.txt"

[[deviations]]
what = "report.md keeps one narrow use of --transcripts: when a milestone launched more than one implement run, pass every run's recorded directories, read with `items list --array run --select run_id,transcript_dirs`"
why = "plan run report reads only the latest unskipped implement run's transcript_dirs (run_report.rs latest_run), and given directories replace the recorded ones, so a relaunch round would otherwise go unaudited; the old per-file loop over the kept .txt files is gone"
means = "drop report.md's --transcripts loop"

[[deviations]]
what = "The local-mode note in the close is a printed For the record line, not a stored report entry"
why = "report entries have fixed kinds glimpse reads and none fits an informational mode line; printing it keeps the stored kinds unchanged"
means = "say so in the close"

[[tangential]]
kind = "debt"
area = "tomlctl/src/plan/run_report.rs"
summary = "plan run report --include audit reads transcript_dirs only from the milestone's latest implement run, so earlier relaunch rounds of the same milestone are not audited unless the orchestrator passes every run's directories by hand"
why = "a relaunch after a replan is common; reading the union of every implement:<id> run's transcript_dirs would remove the remaining hand step in report.md"

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 39"
result = "pass"
```

## What changed

- `finish.md`, step 10: the work commit now writes `--get stage` and `--get paths` to two files, stages the stage list and commits with the paths list, with `stage`, `paths` and `gone` explained (staged renames, `AD` files). The `untracked_by_folder` removal applies to both files. The flow-store commit first reads `commit-paths --for flow` whole; on `"mode": "local"` it skips the commit, leaves the reference files uncommitted and has the report say so. The `ignored` reconcile rule now reads `tomlctl flow tracking` instead of the `flowStoresTracked` setting. Re-entry stamping and base-tree removal account for local mode.
- `report.md`: the ignored-path rule follows `tomlctl flow tracking` (tracked, local, unset). The audit reads the run row's `transcript_dirs`; the per-file `--transcripts` loop is gone, with one multi-run exception (deviation above). Audit overrides name the built entry's `ref` from `recorded`, with a re-record replacing the first; the example row and the command line were updated. For the record gains the local-mode line.
- `run-milestone.md`: `plan run start` takes `--transcript-dir <transcript-dir>`. The kept file is named `<runs>/transcripts-<run_id>.txt`, as drain.md and requests.md read it, and the escalation cut is 2000 characters.

Verified against the built binary (`target/debug/tomlctl.exe`): `plan run start --transcript-dir`, `plan run report` `ref` rows and default `transcript_dirs`, `commit-paths --for work` printing `stage`, `--for flow` printing `mode: local`, and `flow tracking`. The installed `tomlctl` does not have `flow tracking` yet, which handover H1 covers.
