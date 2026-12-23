Status: done — SKILL.md names the four modes and the rules, session.md holds the seven steps, the draft and what each mode does differently

```toml run-note
files_touched = [
  "claude/skills/design-language/SKILL.md",
  "claude/skills/design-language/references/session.md",
]

[[deviations]]
what = "A chosen value the token source lacks is listed before the confirmation, and the user is asked whether to change the token source now or leave it; if left, and always from a plan, it becomes one line under Open questions"
why = "The document may hold no values and the draft is deleted, so a colour or size chosen from specimens would otherwise be lost. Always editing the tokens would restyle every screen unasked; never editing them would leave the choice nowhere."

[[deviations]]
what = "An accepted pattern in a document with no Choosing a part table is written as a bold-opening paragraph under Layout, and the caller is told"
why = "A table with one row makes tomlctl design check report every other shared part as missing"

[[deviations]]
what = "The short mode's first question offers a placeholder, the whole session, or not now; a project with an undeclared document is offered the declaration of that one"
why = "The dialogue rule asks for a leave-it option, and a missing design home is only a warning in the plan check"

[[deviations]]
what = "A link is fetched, and a screenshot is also asked for when the fetch gives only the words"
why = "A fetched page often comes back as text, which shows nothing of its look"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 20"
result = "pass"
```

## What changed

`SKILL.md` (new): how to tell the four modes apart from `tomlctl design show`, the one-area form, which reference to read when, seven rules, and the closing `tomlctl design check`. It links document.md and grades.md and restates neither.

`references/session.md` (new): the draft with its opening lines, where to look for one and what to offer when it is found; the seven steps; then a revision, the short session from a plan, one area, and adding one accepted pattern.

## For the tasks that call it

- `SKILL.md` runs the `design` row of `flow-preflight` unless the calling command has run its own pre-flight. That row is another task's and was not there when this was written.
- The adding mode expects the caller to name the pattern, its job, its part if it has one, and where it is used. It returns the paths to stage.
- The short mode can end with nothing written, when the user picks "not now". The planner has to be able to go on from that.

The session itself has not been run with a user; only the text checks have.
