Status: done — an unreadable gate round keeps the reproduce check owed, `settle` lists the owed duplicate check, one query for a milestone's refs, and three wording fixes in the engine pages

```toml run-note
files_touched = ["tomlctl/src/plan/next.rs", "tomlctl/src/plan/origin.rs", "tomlctl/tests/plan_next.rs", "tomlctl/src/plan/gate/verdict.rs", "tomlctl/src/plan/commit_paths.rs", "tomlctl/src/tasks/schema.rs", "claude/skills/implement-engine/references/reentry.md", "claude/skills/implement-engine/references/duplicate-check.md", "claude/skills/tomlctl/references/plan-next.md"]

[[provides]]
symbol = "Store::milestone_refs"
path = "tomlctl/src/tasks/schema.rs"
use = "the refs of the rows of one milestone"
changed = ""

[[provides]]
symbol = "Origin::GateStopped"
path = "tomlctl/src/plan/origin.rs"
use = "a row added because a gate was stopped on purpose"
changed = "Origin::Gate(None) now only means a gate fix round whose number cannot be read; it no longer covers a stopped gate"

[[reuse]]
need = "the refs of a milestone's rows"
found = "four identical queries in next.rs, gate/verdict.rs and commit_paths.rs, no helper"
did = "new"

[[reuse]]
need = "tell a stopped gate from an unreadable gate round"
found = "tomlctl/src/plan/origin.rs Origin"
did = "extended"

[[reuse]]
need = "which copies are worth having once"
found = "claude/skills/implement-engine/references/shared-code.md, Which copies are worth a fix"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 43"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^plan_next::/) + test(/plan::origin::/)'"
result = "pass"
```

## What changed

- `origin.rs`: `gate <id> stopped: ` reads as its own variant, `GateStopped`. The test table gains an unreadable gate round.
- `next.rs`: any gate fix round, readable or not, now makes the reproduce check owed again; a stopped gate still does not. `beside` is worked out for step `settle` as for `reproduce`.
- `schema.rs`, `next.rs`, `gate/verdict.rs`, `commit_paths.rs`: the four copies of the query call `Store::milestone_refs`. `step` in `next.rs` keeps building its refs from rows it already holds.
- `plan_next.rs`: the `beside` test tries a milestone with no gate command. A new test covers `beside` at step `settle`, with a stored `reproduces` verdict and with a finding left without one. Another covers the unreadable round and the stopped gate.
- `reentry.md`: step `settle` goes to "Read the store and act", with the duplicate check when `beside` lists it, and to the Settle drain only for `settles` links.
- `duplicate-check.md`: an `other` copy must also be worth having once by `shared-code.md`. The search for a home's holders covers parent folders and the goals of deferred milestones. Section 5 gets the reproduce verdicts first for either step.
- `plan-next.md`: the `beside` row names `settle` too, and calls them checks to settle together with `step`.

What users see changed: `plan next` can print `beside: ["duplicates"]` with step `settle`, where it was always empty.

The two `beside` cases went into a test of their own rather than the existing `reproduce_names_...` test the detail named, since they assert another step. The milestone-wide accept check is the gate's and was not run. All 39 selected tests passed.
