Status: done — the Agent-wave page gives a verifier the Workflow's instruction and describes the wave index's escalations as they are built

```toml run-note
files_touched = ["claude/skills/review-engine/references/agent-waves.md"]

[[provides]]
symbol = "Verifier prompt"
path = "claude/skills/review-engine/references/agent-waves.md"
use = "the prompt a fallback wave gives a verifier, for a single finding, a batch or a panel seat"
changed = "the instruction matches the Workflow's and no longer spells out the blocked-finding steps; the batch line also names defect and reverify batches"

[[reuse]]
need = "the verifier instruction"
found = "claude/workflows/review-pipeline.js verifierAsk"
did = "followed"

[[reuse]]
need = "how a cell's escalations are indexed"
found = "claude/workflows/review-pipeline.js collectEscalation"
did = "followed"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 191"
result = "pass"
```

## What changed

`claude/skills/review-engine/references/agent-waves.md`:

- Verifier prompt: the instruction is the one `verifierAsk` builds, with the batch and panel seat forms. The `blocked_on` text and the sentence a panel seat got in its place are gone.
- The `batch:` line names `verify-<cell id>-<minor|cleanup|defect>` and `reverify-<wave>`. The defect kind is spelled as `review-pipeline.js` spells it; the reverify name is built only in `plan-review.js`, and is spelled as there.
- Wave index: `escalated` counts the cell's entries in `escalations`; blank entries are dropped, texts trimmed, and one over 2000 characters ends in ` [cut]`.

No script was edited. The uncommitted changes already in the page and the two scripts were left as found.
