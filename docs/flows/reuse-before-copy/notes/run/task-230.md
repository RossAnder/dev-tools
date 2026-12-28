Status: done — an accepted gate run settles by the held run only when no row was added after it; otherwise the full list runs

```toml run-note
files_touched = ["claude/skills/implement-engine/references/finish-reentry.md", "claude/skills/implement-engine/references/reentry.md", "claude/skills/implement-engine/references/gate.md"]

[[provides]]
symbol = "Stamping on re-entry"
path = "claude/skills/implement-engine/references/finish-reentry.md"
use = "settling an unstamped milestone at re-entry, an accepted gate round included"
changed = "an accepted milestone still at the gate step runs the full list when a row was added after the accepted run, or nothing held or unjudged is owed; before, it was always sent to the held run"

[[provides]]
symbol = "An owing run at re-entry"
path = "claude/skills/implement-engine/references/gate.md"
use = "telling whether the latest gate run owes only a held run"
changed = "gives the two reads that show whether a row was added after the run, and applies that condition to an accepted run as well as a passing one"

[[reuse]]
need = "the rule for an accepted gate at re-entry"
found = "claude/skills/implement-engine/references/finish-reentry.md, Stamping on re-entry"
did = "extended"

[[reuse]]
need = "a read of the rows added after a gate run"
found = "claude/skills/implement-engine/references/visual.md, The closing gate, which compares at values for visual fix rows only"
did = "followed"

[[reuse]]
need = "the refs of a milestone's rows"
found = "claude/skills/implement-engine/references/apply-rows.md, the tasks list --pluck ref command"
did = "followed"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 230"
result = "pass"
```

## What changed

- `finish-reentry.md`, "Stamping on re-entry": while `plan next` names `gate` for an accepted milestone, it owes a held run only when no row was added after the accepted run and a held command or unjudged proof is still owed. In every other case it runs the full list by gate.md, step 7. The last branch now says when it applies in place of "Otherwise".
- `reentry.md`, "Unstamped milestones": the second copy of the rule is replaced by a link to that section.
- `gate.md`, "An owing run at re-entry": the condition that no row of the milestone was added after the run now covers the accepted case too. The section never said how to tell, so it now lists the rows added since the run's `at` and the milestone's refs. This matches the test `plan next` makes (`added_after` in `tomlctl/src/plan/next.rs`). Both commands were run against this flow's store and work.

The accept check runs at the milestone's gate and was not run here.
