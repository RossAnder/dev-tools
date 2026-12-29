Status: done — the pages and finder agents now agree on the unlisted folders and on checks per cell

```toml run-note
files_touched = [
  "claude/skills/implement-engine/references/drain.md",
  "claude/skills/implement-engine/references/run-milestone.md",
  "claude/skills/review-engine/references/compose.md",
  "claude/agents/review-finder.md",
  "claude/agents/review-finder-cf.md",
]

[[tangential]]
kind = "debt"
area = "docs/design/review-system.md"
summary = "The review plan bullet in docs/design/review-system.md still says a cell takes one check:<id>"
why = "A cell may hold up to three checks, as the review reference and bind_cell say"
proposal = "Say up to three check entries there, or mark the design doc as historical"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 132"
result = "pass"
```

## What changed

- `drain.md`, `run-milestone.md`: removed each page's own list of the folders the lane check never lists. Both paragraphs still point to `plan-engine.md`, which holds the list. A reader of these two pages no longer sees the folder names inline and follows that link for them.
- `compose.md`: the bundling rule now says a `check:` concern bundles only with other checks, three at most. This matches `bind_cell`.
- `review-finder.md`, `review-finder-cf.md`: a cell may carry up to three `check:<id>` entries. A running session picks the agent change up only from its next start.

`plan-engine.md` and `review.md` were not edited.
