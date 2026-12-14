Status: done — review stage 0 resolves the flow with one `tomlctl flow resolve` call; envelope, sync-v1 and import steps gone

```toml run-note
files_touched = [
  "claude/skills/review-v2-engine/SKILL.md",
  "claude/skills/review-v2-engine/references/plan-flow.md",
  "claude/commands/review-v2.md",
  "claude/commands/optimise-v2.md",
  "tomlctl/src/cli/dispatch/tests/carriers.rs",
]

[[deviations]]
what = "Also rewrote stage 1's plan-family scope bullet (dropped 'the plan path in markdown mode') and deleted review-v2.md's '/review is unchanged ... writes no v1 ledger' sentence, keeping 'skips the user-inputs sweep'"
why = "Both are survey-1 section 2 items for these files; the plan family is flow-only after this task removes the import step, so the markdown-mode scope had no route left"
means = "detail work list"

[[deviations]]
what = "No one-line 'flow: <slug> | none' replaces the bootstrap summary line, and no flow doctor call was added"
why = "The detail says to remove the bootstrap summary line and does not ask for doctor; R1 left both open and the detail settled them by omission"
means = "survey-1 R1"

[[tangential]]
kind = "debt"
area = "claude/commands/review-plan-v2.md"
summary = "Still describes markdown mode, envelope.resolved.slug, review sync-v1 and the engine's plan-family import step, which the engine no longer has"
why = "Its stage 0 text now points at engine steps that do not exist; a sibling task of milestone B owns the file"

[[tangential]]
kind = "debt"
area = "claude/skills/review-v2-engine/SKILL.md"
summary = "The References list still describes measurement.md as holding 'the v1 baselines'"
why = "Should follow whatever the measurement.md task decides about v1 baselines"

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 15"
result = "pass"
```

## What changed

- `claude/skills/review-v2-engine/SKILL.md`: the flow-less `<scope>` rule now sits in the engine. It takes the first present of: the last component of the first path argument, a feature-name argument, the current branch, or `recent`. The result is slugged to `^[a-z0-9][a-z0-9-]{0,63}$`, and a value that comes out empty becomes `recent`. In stage 0, step 3 is now one `tomlctl flow resolve [--flow <slug>] [--path <p>]... --branch "$(git branch --show-current)"` call. It binds the top-level `slug` when `resolved` is true. A non-zero exit stops the run and never falls back to a flow-less scope. An explicit `--flow` on a closed flow still binds it. The sync-v1 step is removed, and the old step 5 is now step 4. The plan-family import step is now a one-line hand-off to `references/plan-flow.md`. The `--flow` steering flag now feeds `flow resolve --flow`. The `flow-bootstrap` count is gone from the agent total, and the markdown-mode wording is gone from the plan-family delta and from stage 1's plan scope. The depth envelopes and the `ledger:` line are unchanged.
- `references/plan-flow.md`: the plan family is now described as flow-only. The import-refusal reason and the merge-offer contrasts are gone. Pre-flight step 2 now binds the slug from stage 0's `flow resolve`, and the old step 3 (which skipped sync-v1 and the import) is folded into step 2, so step 4 is now step 3.
- `claude/commands/review-v2.md`: the envelope binding row, the flow-context run step and the v1 sentence are removed.
- `claude/commands/optimise-v2.md`: the envelope row is removed. Stage 0 now uses the engine's `flow resolve` (`--path` for each path token, `--flow` for `--flow`) and the engine's flow-less rule. The `bench:` key rung of the plan is dropped (D19).
- `tomlctl/src/cli/dispatch/tests/carriers.rs`: `flow-contract-flow-context` is dropped from the review-v2.md and optimise-v2.md rows of the required-skills table.

I checked the output shape of `flow resolve` against the installed binary. It prints a top-level `resolved` and `slug`, and `--flow no-such-flow-xyz` exits 1 with an error.
