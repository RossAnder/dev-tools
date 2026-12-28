Status: done — unanswered worker questions no longer fail a fix row, and one asked only to improve a helper is settled on its `done` row

```toml run-note
files_touched = ["claude/skills/implement-engine/references/apply-rows.md", "claude/skills/implement-engine/references/questions.md"]

[[provides]]
symbol = "At the drain"
path = "claude/skills/implement-engine/references/questions.md"
use = "settle a question left on a parked or a done row"
changed = "a done row's question is now released, or its late answer carried to the copy's backlog item or fix row"

[[provides]]
symbol = "Failure on an apply row"
path = "claude/skills/implement-engine/references/apply-rows.md"
use = "what a failed or parked apply row becomes"
changed = "a row waiting on the user stays parked and never counts as an apply failure"

[[reuse]]
need = "what becomes of a row parked on a question its worker posted"
found = "claude/skills/implement-engine/references/questions.md, At the drain"
did = "extended"

[[reuse]]
need = "how a row parked on a needs-user item or a denied write is asked about"
found = "claude/skills/implement-engine/references/finish-reentry.md, Parked rows at the next invocation"
did = "called"

[[tangential]]
kind = "debt"
area = "claude/skills/implement-engine/references/drain.md"
summary = "drain.md step 2 sends the reader to questions.md, At the drain, only for a parked row, not for a done row with a question asked only to improve a helper"
why = "in a session that did not relay the question, the orchestrator may not open the page, and the question stays open"
proposal = "in the done row of drain.md's status table, link to questions.md, At the drain, for a row whose worker posted a question"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 180"
result = "pass"
```

## What changed

- `apply-rows.md`, "Failure on an apply row": a new bullet keeps a row `parked` when it waits on a posted question, a request item ruled `needs-user` or a denied `.claude/` write, and links to the page that settles each. The reclassify bullet and the parked-is-failed bullet are narrowed to match.
- `questions.md`: "What a worker sends" and "Releasing a question" carry the exception for a question asked only to improve a helper. "At the drain" lists the flow's questions and settles those on `done` rows: an open one is released, a late answer goes to the copy's backlog item, or to the fix row the duplicate check mints. Two sentences in "Ask the user" that said every such worker parks, or that the drain always asks again, were corrected to match.

No request or question was posted.
