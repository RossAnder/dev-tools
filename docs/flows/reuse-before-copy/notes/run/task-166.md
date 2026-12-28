Status: done — the survey page alone says how baselines are dispatched and timed, and both carriers point at the triage page for `/apply`

```toml run-note
files_touched = [
  "claude/skills/review-engine/references/survey.md",
  "claude/commands/optimise.md",
  "claude/commands/review.md",
  "claude/skills/review-lenses/SKILL.md",
  "claude/skills/review-lenses/checks/lint-baseline.md",
  "claude/skills/review-lenses/checks/profile-baseline.md",
]

[[deviations]]
what = "The apply hand-off row of both carriers' bindings tables now points at the engine's triage-and-close reference instead of spelling out `/apply` with finding ids"
why = "The row always named explicit ids, while step 4 of that reference prefers a bare call when all picks sit under the run; leaving it would have kept a second, conflicting rule. Keeping the row and fixing only the stage 8 text was the alternative."
means = "the finding's fix, which named only the stage 8 text"

[[deviations]]
what = "optimise.md's stage 2 sentence no longer repeats that all lines go in one dispatch with `keep_going`; it links to the survey page"
why = "The outcome says the survey page alone states how baselines are dispatched"
means = "the finding's fix, which named only the timeout bullet"

[[provides]]
symbol = "6. Baselines — the verification dispatch"
path = "claude/skills/review-engine/references/survey.md"
use = "how baseline commands are dispatched, timed and recorded"
changed = "a command's budget has no ceiling, a slow baseline gets a larger one, and splitting is optional"

[[reuse]]
need = "the rule for a command's time budget in a verification dispatch"
found = "claude/agents/verification.md"
did = "called"

[[reuse]]
need = "where baseline dispatch is described"
found = "claude/skills/review-engine/references/survey.md section 6"
did = "extended"

[[reuse]]
need = "how to name the apply hand-off"
found = "claude/skills/review-engine/references/triage-and-close.md stage 8, step 4"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 166"
result = "pass"
```

## What changed

- `survey.md`, section 6: the 540-second ceiling and its reason are gone. Each command gets the budget it needs, since the verification agent runs every one under `tomlctl gate run`. Splitting stays as an option, with its key rule. The example prompt shows `<seconds>` in place of 540.
- `optimise.md`: stage 2 links to the survey page and keeps the larger budget for a benchmark, now per command. Stage 8 and the bindings row name `/apply` by the triage page, and the `--all` clause and its warning are gone.
- `review.md`: the hand-off bullet and the bindings row do the same.
- `review-lenses/SKILL.md`: a `verification` check runs in the run's one dispatch.
- `lint-baseline.md` and `profile-baseline.md`: both link to the survey page for dispatch and recording. `profile-baseline.md` no longer says anything about a benchmark's `timeout`.
