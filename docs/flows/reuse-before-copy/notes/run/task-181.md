Status: done — each relaunch rule and the fan-out check's list of what it leaves out now has one home

```toml run-note
files_touched = [
  "claude/skills/plan-engine/SKILL.md",
  "claude/skills/plan-engine/references/open-and-challenge.md",
  "claude/skills/plan-engine/references/cold-read.md",
  "claude/skills/plan-engine/references/elaborate.md",
]

[[provides]]
symbol = "What it leaves out"
path = "claude/skills/plan-engine/references/open-and-challenge.md"
use = "the full list of paths the fan-out check skips, and which commits HEAD may move through"
changed = "names the excludes, the backlog store, other flows with an open run, and the HEAD rule"

[[provides]]
symbol = "The open-run rule"
path = "claude/skills/plan-engine/SKILL.md"
use = "how a /plan re-entry settles each open run"
changed = "another session's elaboration is left alone unless the same milestone is being elaborated; relaunch conditions are linked, not restated"

[[reuse]]
need = "open elaboration runs of another session"
found = "claude/skills/plan-engine/references/elaborate.md section 7"
did = "called"

[[reuse]]
need = "when a cold read may be relaunched"
found = "claude/skills/plan-engine/references/cold-read.md Relaunch"
did = "called"

[[reuse]]
need = "what the fan-out check leaves out"
found = "claude/skills/plan-engine/references/open-and-challenge.md section 3"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 181"
result = "pass"
```

## What changed

- `SKILL.md`: the relaunch bullet points to section 6 of open-and-challenge.md and to the "Relaunch" rule of
  cold-read.md, with no condition of its own. `elaborate:<id>` and `cold-read:<id>` runs have their own
  bullet: left alone, except under `--elaborate <id>` for the same milestone, by elaborate.md, section 7. The
  closing paragraph no longer repeats those links.
- `open-and-challenge.md`, section 3: the `ui-directions` launch joins the launches the check runs around,
  and "What it leaves out" is the full list, read from the `specs` and `tolerated` arrays of
  `fanout-check.sh`. It says that a commit in another flow's directories still fails the check. Section 6's
  pointer to the open-run rule now names the elaborating session, since that rule no longer asks.
- `cold-read.md`, Launch: the parenthesis on what is left out is gone, and the link to section 3 covers it.
- `elaborate.md`, 4c: the list of tolerated paths is replaced by a link to section 3.

`elaborate.md`, section 7, the "Relaunch" rule of `cold-read.md` and the script are unchanged.
