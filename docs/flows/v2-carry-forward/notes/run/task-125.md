Status: done — the lane check no longer lists paths under the run folder

```toml run-note
files_touched = [
  "tomlctl/src/plan/lane.rs",
  "tomlctl/tests/plan_emit.rs",
  "claude/skills/tomlctl/references/plan-engine.md",
  "claude/skills/implement-engine/references/run-milestone.md",
  "claude/skills/implement-engine/references/drain.md",
]

[[reuse]]
need = "leave a folder out of the lane check's tree read"
found = "tomlctl/src/plan/worktree.rs uncommitted, its skip prefixes"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 125"
result = "pass"
```

## What changed

- `tomlctl/src/plan/lane.rs`: `tree_lane` passes the run folder, named by `IMPLEMENT_RUNS_DIR`, to `worktree::uncommitted` beside the store and run-note folders; its doc comment says so. This covers the check both with and without `--preflight`.
- `tomlctl/tests/plan_emit.rs`: added `lane_check_leaves_out_the_run_folder`. tomlctl gives the run folder its own `.gitignore` when it creates it, so the test removes that file to run where the folder is not ignored. Before the fix the test failed, listing two files under the run folder.
- `claude/skills/implement-engine/references/run-milestone.md` and `drain.md`: removed the sentences telling the orchestrator to drop these paths.
- `claude/skills/tomlctl/references/plan-engine.md`: the `out_of_lane` row names the run folder among the paths never listed.
