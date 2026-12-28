Status: done — both modes of review-pipeline read `store` in one place, and the two review scripts share one verifier text

```toml run-note
files_touched = [
  "claude/workflows/review-pipeline.js",
  "claude/workflows/plan-review.js",
  "claude/workflows/implement-visual.js",
  "scripts/shared-blocks.toml",
  "claude/workflows/tests/harness.test.mjs",
  "claude/workflows/tests/visual.test.mjs",
]

[[provides]]
symbol = "readStore"
path = "claude/workflows/review-pipeline.js"
use = "read the store argument of a review Workflow into its flag, or the reason it is refused"
changed = "a wave now also refuses a slug beside a scope, and a slug or scope that is not of slug form; its refusal says what is wrong with the store instead of `store.slug|store.scope`"

[[provides]]
symbol = "verifierAsk"
path = "claude/workflows/review-pipeline.js"
use = "what a Workflow asks of a review verifier: the show command, the --by flags and the return shape (block workflow-review-args)"
changed = "the prompt no longer repeats how to challenge a block, what a panel seat may not do, or weighing rule-outs, all of which the verifier's own body states"

[[reuse]]
need = "read the store argument"
found = "claude/workflows/review-pipeline.js reproduce mode's inline check"
did = "extended"

[[reuse]]
need = "the form of a milestone id"
found = "claude/workflows/implement-milestone.js MILESTONE_ID, block workflow-milestone-id"
did = "called"

[[reuse]]
need = "the form of a capture state's name"
found = "SLUG in the workflow-base block"
did = "called"

[[reuse]]
need = "the verifier prompt"
found = "claude/workflows/review-pipeline.js verifierPrompt and claude/workflows/plan-review.js reverifyPrompt"
did = "extended"

[[tangential]]
kind = "debt"
area = "claude/skills/review-engine/references/agent-waves.md"
summary = "The Verifier prompt section still holds the old verifier instruction, with the blocked_on and panel-seat sentences, while its lead line says the instruction is the Workflow's"
why = "A run on the Agent-wave fallback gives its verifiers a different reminder than the Workflow does, the drift this change removed between the two scripts"
proposal = "Replace the instruction with the text of verifierAsk in review-pipeline.js, and drop the unblock-sentence clause from the panel seat bullet"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 170"
result = "pass"
```

## What changed

- `review-pipeline.js`: `readStore` returns `{ flag, problem }` and serves both modes. The local milestone
  pattern is gone and the script carries the `workflow-milestone-id` block. The `ledger:` line that both
  reproduce prompts built is computed once, since the variables it read are gone. `verifierPrompt` keeps its
  header lines and ends with `verifierAsk`.
- `plan-review.js`: `reverifyPrompt` keeps its header lines and ends with `verifierAsk`.
- `implement-visual.js`: `STATE` is gone; states and controls are checked against `SLUG`.
- `shared-blocks.toml`: `review-pipeline.js` is listed under `workflow-milestone-id`.
- Tests: a wave and a reproduce launch are refused for both keys, none, or a malformed one; a scope store
  reaches the prompts of both modes; the verifier text for a single finding, a panel seat and a batch; and
  a capital or an underscore in a state or control name is refused.

`SCRIPT_VERSION` was left alone in all three scripts: the earlier task of this milestone already raised each
by one, uncommitted.

Refusing a scope that is not of slug form loses nothing: `resolve` in `tomlctl/src/review/store.rs` runs
`validate_slug` on a scope too.

The scripts put the store value into shell commands. The check now runs before any prompt is built, in both
modes, on the type as well as the form, so an array or a number is refused too.
