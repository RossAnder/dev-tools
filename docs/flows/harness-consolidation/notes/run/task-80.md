Status: done — agent files and shared-block manifest carry no v2 name; every shared block verifies

```toml run-note
files_touched = [
  "scripts/shared-blocks.toml",
  "claude/agents/plan-challenger.md",
  "claude/agents/plan-cold-reader.md",
  "claude/agents/plan-executor.md",
  "claude/agents/plan-investigator.md",
  "claude/agents/plan-review-lead.md",
  "claude/agents/plan-worker-deep.md",
  "claude/agents/plan-worker-lite.md",
  "claude/agents/review-checker.md",
  "claude/agents/review-finder-cf.md",
  "claude/agents/review-finder.md",
  "claude/agents/review-surveyor.md",
  "claude/agents/review-sweeper.md",
  "claude/agents/review-verifier.md",
  "claude/agents/ui-inspector.md",
]

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 80"
result = "pass"
```

## What changed

The rename edits were already in the working tree when this run started (an earlier attempt's work, row still `pending`); this run reviewed them against the spec rather than redoing them, and confirmed them with the task check.

- `scripts/shared-blocks.toml`: blocks `plan-v2-note-writer` and `review-v2-store-writer` renamed to `plan-note-writer` and `review-store-writer`; the "v2" wording in their comments dropped.
- `claude/agents/*` (14 files): block markers follow the manifest renames; preloads and skill references `review-v2-method` become `review-method` (and the other plain skill names); `.implement-v2-runs` becomes `.implement-runs` inside the `plan-worker-procedure` and `plan-worker-forbidden-ops` blocks in both plan workers, byte-identical between them; the question record's `author` becomes `implement`; "v2 plan", "v2 review", "v2 store" and similar prose lose the "v2".
- `forbidden-working-tree-ops` is carried only by `implement-lite.md` and `implement-deep.md`, neither of which was touched, so its pinned hash is unaffected.

`rg -i v2` over `claude/agents` and the manifest returns nothing. The task check ran both accept checks (no `-v2` name; `verify-shared-blocks.sh`) and the files-form gates: 4 pass, 0 fail.
