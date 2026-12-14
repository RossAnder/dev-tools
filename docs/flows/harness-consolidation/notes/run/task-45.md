Status: done — research agents read as general investigators; research-method and research-finding-record blocks name no ledger or apply budget

```toml run-note
files_touched = ["claude/agents/research-deep.md", "claude/agents/research-lite.md", "claude/agents/plan-investigator.md"]

[[deviations]]
what = "Also replaced 'orchestrator' with 'caller' (or a neutral phrasing) in the research agents' openers, Licence, escalate tag and Scope sections, outside the description and caps the survey named"
why = "The outcome asks that they read as general investigators; an ad hoc main session is not an orchestrator. Easy to unwind and nothing user-visible beyond wording"
means = "survey-2 work list for research-deep.md and research-lite.md"

[[deviations]]
what = "needs-plan routing reworded to 'saying it needs a plan before anyone edits' rather than the orchestrator routing it to planning"
why = "Survey said the routing stays valid ad hoc as 'say it needs a plan'; this is that wording"
means = "survey-2 research-deep.md :53-72"

[[tangential]]
kind = "debt"
area = "claude/agents/research-deep.md"
summary = "The research-read-only block still says 'leave it to the orchestrator's `verification` agent', in research-deep, research-lite and plan-investigator"
why = "Survey lists the block as surviving unchanged, so it was left; it is mild orchestrator wording an ad hoc caller may not have"

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 45"
result = "pass"
```

## What changed

- `claude/agents/research-deep.md`: description rewritten for ad hoc use (no /optimise, /review, /review-plan); opener, Licence and Scope speak of the caller; caps drop the v1 caller ceilings ("the dispatch prompt's per-call values win; a raised ceiling or a target is never a quota"); the two shared blocks edited as below.
- `claude/agents/research-lite.md`: description rewritten as mechanical lookups (library versions, API signatures, docs, tooling, completeness sweeps, package-quality checks), naming no /review, /test-bootstrap, /plan-new or /plan-update; opener, escalate tag and Scope speak of the caller; caps drop the `/review` ceiling; shared blocks as below.
- `claude/agents/plan-investigator.md`: only inside the two blocks.

Shared-block edits, identical in all three carriers:
- research-method: "items already in the ledger" became "items already recorded in a review store or the backlog".
- research-finding-record: "such as the ledger's `severity`, `effort` and `category`" became "such as a severity"; "the declared set is the apply flow's budget" became "the declared set is the fix's file list"; needs-plan no longer promises orchestrator routing.

tomlctl-for-agents, research-read-only and research-delivering blocks are untouched. The task check (which covers both accept checks, the forward rg check and shared-block parity) passed.
