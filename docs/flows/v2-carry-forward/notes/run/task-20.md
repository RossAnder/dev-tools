Status: done — a new brief opens with `## Request`, and an empty one is reported and is the user's to edit

```toml run-note
files_touched = [
  "tomlctl/src/plan/open.rs",
  "tomlctl/src/plan/check.rs",
  "tomlctl/src/plan/view.rs",
  "tomlctl/src/review/tier.rs",
  "tomlctl/tests/plan_open.rs",
  "tomlctl/tests/plan_check.rs",
  "tomlctl/tests/plan_view.rs",
  "tomlctl/tests/plan_lifecycle.rs",
  "claude/skills/tomlctl/references/plan.md",
  "claude/skills/tomlctl/references/plan-check.md",
  "claude/skills/tomlctl/references/review-dispositions.md",
  "claude/skills/review-method/references/plan-records.md",
  "claude/skills/review-engine/references/plan-flow.md",
  "claude/skills/apply-engine/SKILL.md",
]

[[provides]]
symbol = "plan::check::empty_sections"
path = "tomlctl/src/plan/check.rs"
use = "name the brief sections that stand empty, for both the check and the digest view"
changed = "replaces the copy in plan view; Request is named only where its heading is there"

[[provides]]
symbol = "plan::check::REQUEST_SECTION"
path = "tomlctl/src/plan/check.rs"
use = "the heading of the brief section holding the user's own words"
changed = ""

[[reuse]]
need = "telling which brief sections stand empty"
found = "plan::check::brief_findings and plan::view empty_sections"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 20"
result = "pass"
```

## What changed

- `plan/open.rs`: `Request` is the first of `BRIEF_SECTIONS`, left empty by the skeleton; backlog seeding is unchanged.
- `plan/check.rs`: `REQUEST_SECTION` sits beside `REQUIRED_SECTIONS`; `empty_sections` is the one list of empty sections.
- `plan/view.rs`: the digest calls `check::empty_sections`. A missing brief still lists the required sections only.
- `review/tier.rs`: `brief#Request` is user-owned; the module comment counts five sections.
- Tests: `request_section` cases in `plan_open.rs` and `plan_check.rs`, a request in `plan_view.rs`'s brief that the worker view must not hold, and words under Request in `plan_lifecycle.rs`.
- Pages: the six listed pages name the section; `/apply`'s step 4 says seven sections and what Request holds.

`plan.md` and `plan/view.rs` already held another task's uncommitted edits, which are left as found.
