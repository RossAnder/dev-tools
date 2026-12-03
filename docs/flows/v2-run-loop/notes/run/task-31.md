Status: done — review triage is now a set of pickers, its apply picks are recorded with --picks, and triage and close print the v2-dialogue report shape.

```toml run-note
files_touched = ["claude/skills/review-v2-engine/references/triage-and-close.md", "claude/skills/review-v2-engine/references/compose.md"]

[[deviations]]
what = "Chose the triage picker set: one Apply question (Apply all offered / Apply the defects only / Leave them for now, Other names ids), then one question each for decision findings, deferred proposals, advisory, escalations and design-blocked findings; more than four park-recommended advisory items collapse into one 'Park all N' against 'Decide each' question"
why = "The spec names pickers whose labels are the staged reasons but not the question set. Alternatives weighed: one question per finding for apply (14-17 findings would mean five calls, the paste the audit complained of, in picker form), or a multi-select (caps at four options, so cannot list the findings). An all/defects/leave question with Other for explicit ids keeps it to one call and expands to explicit ids at record time. Easy to unwind, prose only."
means = "none stated"

[[deviations]]
what = "Reasons for advisory, proposal and over-ceiling picks live in the option description, which v2-dialogue rule 2 makes the default reason, since a label of 1-5 words cannot carry a reason"
why = "v2-dialogue rule 8 limits labels; rule 2 allows the description to be the default reason"
means = "labels are the staged reasons (task action)"

[[deviations]]
what = "Unhandled wave escalations at close are asked as one picker (Capture them to backlog / Drop them, Other names the ones to keep) rather than listed as offers"
why = "the escalation offer was a free-text ask; v2-dialogue rule 1 makes a pick among known alternatives a picker"
means = "none stated"

[[checks]]
command = "grep -q -- '--picks' claude/skills/review-v2-engine/references/triage-and-close.md"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"
```

## What changed

`claude/skills/review-v2-engine/references/triage-and-close.md`

- Stage 7's presentation is now the v2-dialogue report shape: an opener with what the run found and a numbered list of picks to make, then Built (standing findings grouped by what they would change), Needs you (blocked findings, deferred proposals, advisory, escalations), Decided for you (refuted and contested findings with the audit outcome), and For the record (counts line, report path, untriaged handling). Ids trail; the old item 8 (showing the grammar) is gone.
- A new "The pickers" block defines the triage questions in order; the gate paragraph now covers dismissed, empty and auto-resolved answers and records no apply pick for them.
- Decision findings with more than four options are asked in plain chat, one per turn, quoting the options, and recorded as the option's text; a picked answer or the user's note is staged.
- "The grammar" is now "The mapping": the orchestrator's own table from a pick or an Other answer to verbs, never shown to the user. The `apply` row now records picks with `review triage <ids> --picks --run <run>`.
- Stage 8 step 3 no longer claims /apply-v2 reads picks without a write. It records the picks: "apply all offered" expands to the explicit ids offered, one `--picks --run` call for each run the picks belong to. `--all` is kept only for a whole-store request under Other, confirmed first.
- Step 4 names a bare `/apply-v2 <slug>` (or `--scope`) when every pick is under this run, and explicit ids when the picks span runs.
- Step 7's close summary is the v2-dialogue shape, and the unhandled-escalation offer is a picker.

`claude/skills/review-v2-engine/references/compose.md`

- Over-ceiling: a picker ("Go over the ceiling", with the numbers and reason in its description / "Stay within it"). The staged reason is that description or the user's note, with no second ask.
- Deep confirm: "Launch as composed (Recommended)" with the map as preview, or "Leave it", and adjust through Other. "Leave it" writes no map, leaves the run open, and the close names it as not launched. The headless launch stays, stated as the one exception to v2-dialogue rule 5.

The step-7 close's Decided-for-you list includes "a deep map launched without confirmation". The not-launched case from "Leave it" is named in Needs you implicitly, because the run is left open; plan-flow.md (a sibling's file) owns the plan-family close and is untouched.
