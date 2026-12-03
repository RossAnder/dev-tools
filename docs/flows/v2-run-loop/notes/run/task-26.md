Status: done — implement engine loads v2-dialogue, states the self-edit rule once (rule 9), re-enters from plan next with a step index; settle refutations carry their citation in the option description

```toml run-note
files_touched = ["claude/skills/implement-v2-engine/SKILL.md", "claude/skills/implement-v2-engine/references/apply-rows.md"]

[[deviations]]
what = "The self-edit rule's trigger names all four v2 engine skill directories (implement, plan, review, apply) plus v2-dialogue, while the snapshot covers every engine's references/ (apply-v2-engine has none today) and v2-dialogue's directory; the snapshot's exact layout inside .implement-v2-runs/<slug>/ is left to run-milestone.md's procedure section"
why = "The procedure section belongs to the run-milestone.md task; SKILL.md states the rule and links to the section by its current heading"
means = "detail: snapshot every engine's references/ and v2-dialogue's directory into .implement-v2-runs/<slug>/"

[[deviations]]
what = "The step index sits under Re-entry as two tables, one per settle kind and one per step, rather than one step table"
why = "plan next prints settle kinds as well as steps, and each kind already had its own Re-entry subsection to point at"
means = "detail: a step-to-reference index keyed by plan next's step names"

[[checks]]
command = "grep -q 'plan next' claude/skills/implement-v2-engine/SKILL.md && grep -q 'v2-dialogue' claude/skills/implement-v2-engine/SKILL.md"
result = "pass"

[[checks]]
command = "grep -q 'gate-fix' claude/skills/implement-v2-engine/SKILL.md"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"
```

## What changed

`claude/skills/implement-v2-engine/SKILL.md`:
- A paragraph after the opening tells the engine to load the `v2-dialogue` skill before the first question or report, unless the carrier already loaded it. That skill wins where the engine's text differs from it. The "You ask every user question" bullet now points to the same rule.
- Rule 5 now says "where am I" is `tomlctl plan next`.
- A new rule 9, **Self-edits**, holds the one self-edit rule (D20). When a launched row's files lie under a v2 engine skill or `v2-dialogue`, the engine snapshots every engine's `references/` and `v2-dialogue`'s directory into `.implement-v2-runs/<slug>/`, by run-milestone.md's section "Snapshot a self-edited engine". It reads references from the snapshot until the milestone's commit. `SKILL.md` and agent bodies take effect from the next session, as the 2026-12-03 probe showed. The plan engine's Self-edits paragraph (task 30) can link to `SKILL.md#rules`.
- The Gate row of the step table names gate-list's `rerun` and `lock` keys, passed through byte for byte, and the `--narrow <n>` list for a fix round.
- The Re-entry settling row is skipped when `plan next` lists nothing under `settle`.
- Re-entry now starts from `tomlctl plan next --slug <slug>`. It has a settle-kind table (open-run, unstamped, parked, request, failed) and a step index keyed by exactly premises, launch, drain, reproduce, settle, gate, gate-fix, visual, commit and reconcile (C4), using today's file names. A null step means the milestone is past every rule, so the engine picks the next one.

`claude/skills/implement-v2-engine/references/apply-rows.md`, Settle drain step 3:
- The question follows `v2-dialogue`, with the fix and its evidence in each option's preview, and defer as the leave-it option.
- A refutation's option label states the reason, and its description carries the `Refuted:` citation.
- Step 4 takes the `--citation` from the picked option's description, or from the user's note when there is one.

Coordination: run-milestone.md (task 25, in flight) must keep the heading "Snapshot a self-edited engine" for rule 9's link to resolve. The dispatch tests passed with the current heading.
