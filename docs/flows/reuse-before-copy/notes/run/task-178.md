Status: done — the commit step, the re-entry page and the step table all go by `gate_passed` or `plan next`, never by an acceptance alone

```toml run-note
files_touched = [
  "claude/skills/implement-engine/references/finish.md",
  "claude/skills/implement-engine/references/finish-reentry.md",
  "claude/skills/implement-engine/SKILL.md",
]

[[reuse]]
need = "the test for when an accepted gate lets a milestone commit"
found = "claude/skills/implement-engine/references/gate-fix.md, Past the last round"
did = "called"

[[tangential]]
kind = "defect"
area = "claude/skills/implement-engine/SKILL.md"
summary = "The step table's Visual pass and Finished look rows still skip only when the gate has neither passed nor a gate acceptance for its last round, so an acceptance that leaves a held command owed does not hold those steps back"
why = "The visual pass could be started from the table before the held run that gate-fix.md puts first; the commit itself is now held back"
proposal = "Give both rows the test the Commit row now has"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 178"
result = "pass"
```

## What changed

- `finish.md`, step 10: the commit runs only when the gate's record prints `gate_passed` `true`, or `plan next` names a step past the gate, which it also does for a milestone with no gate. It links to `gate-fix.md`, "Past the last round". What it says about the visual pass and the look means the same as before.
- `finish-reentry.md`, "Stamping on re-entry": an accepted milestone goes on once `plan next` names a step past the gate. While it still names `gate`, the milestone owes a held run, settled by `gate.md`, "An owing run at re-entry", and never by the full list. This is what `reentry.md`, "Unstamped milestones", already says.
- `SKILL.md`, Commit row: the acceptance clause is now the negation of the same test, with the link.

The Visual pass and Finished look rows of the same table carry similar wording. The finding names only the Commit row, so they are left and recorded above.
