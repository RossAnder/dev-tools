Status: done — plan-review triage and rule-out hits now point to the pages that own them

```toml run-note
files_touched = ["claude/commands/review-plan.md", "claude/agents/plan-review-lead.md"]

[[provides]]
symbol = "Stage 7 — triage"
path = "claude/commands/review-plan.md"
use = "triage of the user and question tiers follows plan-flow.md section 7"
changed = "no option names or verbs of its own for those tiers; a revised question-tier row is recorded as addressed, as section 7 says"

[[provides]]
symbol = "Phase settle — rule-out hits"
path = "claude/agents/plan-review-lead.md"
use = "rule-out hits are decided by compose.md section 7, Rule-out hits"
changed = "a hit about another claim is no longer re-verified"

[[reuse]]
need = "plan-review triage by tier"
found = "claude/skills/review-engine/references/plan-flow.md section 7"
did = "called"

[[reuse]]
need = "deciding rule-out hits"
found = "claude/skills/review-engine/references/compose.md section 7, Rule-out hits"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 168"
result = "pass"
```

## What changed

- `claude/commands/review-plan.md`, stage 7: the User tier and Question tier bullets are pointers to `plan-flow.md` section 7.
- `claude/agents/plan-review-lead.md`, settle step 4: each hit is decided by `compose.md` section 7, Rule-out hits. The step keeps the lead's own parts: the ids go under `reverify` (and `reverify_single`), and ids already under `unverified` are left out.
