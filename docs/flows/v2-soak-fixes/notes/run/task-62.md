Status: done — drain check now applies before every worker return

```toml run-note
files_touched = ["claude/agents/plan-worker-lite.md", "claude/agents/plan-worker-deep.md"]

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 62"
result = "pass"

[[checks]]
command = "bash scripts/verify-shared-blocks.sh"
result = "pass"
```

## What changed
Step 11 of the plan-worker-procedure block now says the drain check runs before every return, including the early returns in steps 3 and 5 and under Asking the user; step 1's wrong-root return is exempt. The `drain` paragraph says "the drain check found". Both agent files are identical in the block.
