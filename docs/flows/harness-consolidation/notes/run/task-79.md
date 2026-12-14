Status: done — six plain-named Workflow scripts added beside the untouched -v2 ones; node tests and correlate.rs moved to the plain names

```toml run-note
files_touched = [
  "claude/workflows/implement-milestone.js",
  "claude/workflows/implement-visual.js",
  "claude/workflows/plan-investigate.js",
  "claude/workflows/plan-prove.js",
  "claude/workflows/plan-review.js",
  "claude/workflows/review-pipeline.js",
  "claude/workflows/tests/harness.test.mjs",
  "claude/workflows/tests/visual.test.mjs",
  "tomlctl/src/agents/correlate.rs",
]

[[deviations]]
what = "Dropped 'v2' from the meta descriptions too ('one v2 milestone' became 'one milestone', 'a v2 plan' became 'a plan'), and pointed whenToUse at the renamed skills and commands (implement-engine, plan-engine, review-engine, /review-plan)"
why = "The action asks for plain names inside the scripts; the skill names follow the sibling rows' renamed skill directories"
means = ""

[[deviations]]
what = "correlate.rs: also changed the relayed request '/implement-v2 my-flow' to '/implement my-flow' and the flow-less ledger line '.claude/reviews/my-scope.toml' to '.claude/review/my-scope.toml'"
why = "The accept check forbids any '-v2' in correlate.rs; the flow-less path now matches layout::REVIEW_SCOPE_DIR"
means = ""

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 79"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- agents::correlate"
result = "pass"
```

## What changed

- `claude/workflows/{implement-milestone,implement-visual,plan-investigate,plan-prove,plan-review,review-pipeline}.js`:
  copies of the six -v2 scripts with plain meta names (plan-review per D1, review-pipeline for
  review-v2.js), plain skill and command names in the descriptions, the plan-review child launch
  and its failure messages naming `review-pipeline`, and the ledger line
  `ledger: .claude/flows/<slug>/review.toml` in plan-review's arg check and review-pipeline's two
  reproduce prompts. The six -v2 files are byte-identical (`git diff` shows nothing on them).
- `claude/workflows/tests/harness.test.mjs`, `visual.test.mjs`: load only the plain files; header
  comments, SCRIPTS keys, `rt.run` names, test titles and the LEDGER constant use the plain names.
- `tomlctl/src/agents/correlate.rs`: test literals use `review.toml`, the test
  `ledger_line_attributes_review_v2_store` is now `ledger_line_attributes_review_store`; the
  pattern already comes from `layout::REVIEW_STORE_FILE`. The correlate tests (31) were run by hand
  in an earlier attempt of this task, since no accept check selects them, and passed.

## Task check

An earlier attempt of this task made these edits and saw the task check fail only on sibling
files in flight (`cli::dispatch::tests` over skill references, workspace clippy over glimpse).
This run found the edits in place, changed nothing further, and the task check now exits 0 with
all six checks passing.
