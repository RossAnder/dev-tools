Status: done — the shared store-writer block gives each review agent its own scratch subdirectory

```toml run-note
files_touched = [
  "claude/agents/review-finder.md",
  "claude/agents/review-finder-cf.md",
  "claude/agents/review-verifier.md",
  "claude/agents/plan-executor.md",
  "claude/agents/review-surveyor.md",
  "claude/agents/review-sweeper.md",
  "claude/agents/review-checker.md",
]

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 45"
result = "pass"

[[checks]]
command = "bash scripts/verify-shared-blocks.sh"
result = "pass"
```

## What changed

In all seven carriers of the shared block `review-store-writer`, two sentences now follow the one
on staging payloads. They send scratch files and probe repositories to a subdirectory of the
session scratchpad named for the run and the agent's cell, batch, finding or task id, plus its
seat on a panel, and forbid deleting anything there outside that subdirectory.

The wording is the finding's fix sketch, which extends its `edit` text with the task id, the panel
seat, the lens-name ban and the delete rule. The block stays byte-identical across the seven files.

Linked agent files reach a session only from its next start, so agents in a session already
running keep the old text.
