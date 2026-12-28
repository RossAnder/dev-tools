Status: done — elaboration reads the run record and the open backlog before it plans, and scans its commit for secrets

```toml run-note
files_touched = ["claude/skills/plan-engine/references/elaborate.md"]

[[provides]]
symbol = "1. Preconditions"
path = "claude/skills/plan-engine/references/elaborate.md"
use = "the five reads of the run record and the backlog lookup a session makes before detailing a later milestone"
changed = "a session also reads departures, decisions, requests, stopped attempts and what was built for others, and looks up the open backlog items on the milestone's ground"

[[provides]]
symbol = "6. Finish and commit"
path = "claude/skills/plan-engine/references/elaborate.md"
use = "how an elaboration commits what it wrote"
changed = "the listed paths are scanned for secrets before the commit, and a hit goes to the user"

[[reuse]]
need = "look up the backlog items on a milestone's ground"
found = "claude/skills/backlog-capture/references/in-a-flow.md section 1"
did = "called"

[[reuse]]
need = "the outcomes an item gets and how a pick is recorded"
found = "claude/skills/plan-engine/references/open-and-challenge.md, The backlog on this ground"
did = "called"

[[reuse]]
need = "scan committed paths for secrets"
found = "claude/skills/plan-engine/references/approve.md step 2"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 9"
result = "pass"
```

## What changed

`claude/skills/plan-engine/references/elaborate.md`, 2020 bytes larger (39659 to 41679):

- Section 1 gains the five reads of the run record, made once per planning session for all its
  milestones together, and the backlog lookup. A picked item goes into the `closes` of the row that
  does the work, never into the brief.
- The paragraph on `plan drift` now says only what it adds: commits no row owns.
- Section 2 counts the backlog picks in the first round's budget of four questions.
- Section 6 runs approval's scan over the paths of its list before any commit made by that list,
  which includes the early commit made when a UI milestone finds no capture command.

The five reads were run by hand against this flow and `reuse-before-copy`. Each exited cleanly, and
each printed rows in at least one of the two except the stopped attempts, since neither flow's record
holds a parked or failed attempt.
