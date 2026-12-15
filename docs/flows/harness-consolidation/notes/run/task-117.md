Status: done — three lumina documents archived and committed in the archive repo, deleted here

```toml run-note
files_touched = ["docs/design/lumina-epic-focus-concepts.md", "docs/design_handoff_lumina_control", "docs/ideas/lumina-sprint-manager-worktree-merge-queue.md"]

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 117"
result = "pass"
```

## What changed

Copied the three documents into ~/Dev/lumina-archive under archive/docs/ (design/, design_handoff_lumina_control/, ideas/), verified with diff, and made one commit there. Nothing was pushed. Then removed the originals here with rm; the orchestrator stages the deletions.
