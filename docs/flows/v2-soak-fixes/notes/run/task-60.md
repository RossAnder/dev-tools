Status: done — other-slug open-run exclusions are now snapshotted and read back at check; header reworded; three test cases added

```toml run-note
files_touched = ["claude/skills/plan-v2-engine/scripts/fanout-check.sh", "claude/skills/plan-v2-engine/scripts/fanout-check.test.sh"]

[[checks]]
command = "bash claude/skills/plan-v2-engine/scripts/fanout-check.test.sh"
result = "pass"

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 60"
result = "fail"
```

## What changed

- fanout-check.sh (F78): the other-slug open-run list is computed once at snapshot and written to `$scratch/other-open.txt`; check mode reads it back and builds the same `:(exclude)` specs, so the snapshot and check captures use identical pathspecs. The stderr line `excluded open_runs of other slugs: ...` is printed in both modes. A snapshot without the file counts as no other open runs. The scratch dir is now created and resolved before this block. (F81): header reworded to say the backlog store is always excluded, as are other slugs' open runs.
- fanout-check.test.sh (F121): cases 11 (no --exclude, backlog edit passes), 12 (stub tomlctl reports an open run for `other`, write under docs/flows/other passes and stderr names it) and 13 (stub reports none, write exits 1 with `untracked changed`). All 13 cases pass.

## Task check

`tomlctl plan task-check` exited 1 on its single command, the milestone-wide `tomlctl review reproduce-status --expect gone`. Every finding showed `verdict: null`, because the reproduce cells run at the gate (Run by: gate) and have recorded nothing yet. It names no file of mine, so I left it for the gate.
