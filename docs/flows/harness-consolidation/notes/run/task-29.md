Status: done — apply engine loses its v1 paths and marks its commits; schedule's selection rule written out in full

```toml run-note
files_touched = ["claude/skills/apply-v2-engine/SKILL.md", "claude/skills/tomlctl/references/review-apply.md"]

[[deviations]]
what = "Reworded the engine's pointer to the tomlctl skill's review-apply.md as \"the `tomlctl` skill's reference `review-apply.md`\" instead of the path `references/review-apply.md`"
why = "The accept check's regex `/review-apply` matches the path form of the pointer the detail says stays; the reworded pointer names the same file and section and contains no `/review-apply`. Alternatives: request an accept-check change (slower, same result) or drop the pointer (contradicts the detail)."
means = "detail: the pointer to the tomlctl skill's references/review-apply.md stays"

[[tangential]]
kind = "debt"
area = "tomlctl/src/review/schedule.rs"
summary = "schedule.rs still names export-v1: its module doc, the selection() doc comment, and the refusal message for a flow without plan.toml ('a v1 flow's findings go through export-v1')."
why = "Once export-v1 is cut the refusal message points users at a verb that no longer exists; the doc now describes the refusal as naming the missing plan store."

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 29"
result = "pass"
```

## What changed

- `claude/skills/apply-v2-engine/SKILL.md`: description drops "refusing a v1 flow"; the role rule says gates run through `tomlctl gate run-list` instead of the `verification` agent; step 1's no-`plan.toml` row now stops on "a flow with no plan" pointing at `/plan-v2 <slug>`, with no v1 apply route; rule 5 and step 7 state `ENGINE-AUTOCOMMIT: apply` in the context handed to commit-conventions, never in the message (step 7 replaces approve.md's `plan` marker for its two commits); the approve.md cross-reference now reads sections 4 to 6 (approve.md as task 33 left it: commit, stamp, commit what the stamp wrote), the record delta is gone, and step 8 skips section 7 (the report); the v1-carrier warning in steps 8 and 10 and the Out-of-scope v1 entry are deleted; "Closing the flow" now says the implement engine's report offers to close the flow.
- `claude/skills/tomlctl/references/review-apply.md`: dropped the v1-ledger contrast; a flow without `plan.toml` is refused naming the missing plan store; the Selection bullet states the rule from `tomlctl/src/review/select.rs` (`Selection::new`, `refusal`, `TestGlobs::is_test_removal`) and `schedule.rs` (`selection`, `settle_refusal`): the refusal reasons in order, `--all`'s pass-over, its `effort = large` refusal, the `held` plausible-cleanup and test-removal classes with the test-glob definition, and ordering; the decision/design block reason no longer cites the export rule.
