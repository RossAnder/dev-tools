Status: done — visual.md states its cap as two fix rounds with pass r = 3 the last, defers the full gate to one closing run, records disagreement answers as decisions, points fix rows at the inspector note, and follows v2-dialogue

```toml run-note
files_touched = ["claude/skills/implement-v2-engine/references/visual.md"]

[[deviations]]
what = "Visual fix rounds run no gate at all between passes; the full gate runs once in a new 'The closing gate' section, after the pass is done or its last pass accepted, and a failed closing gate's fixes send the milestone back through the pass under the same round"
why = "plan emit gate-list --narrow (tomlctl/src/plan/gate/list.rs narrow_list and fix_rows) lists only failed commands of the round before and rows whose reason opens 'gate <m> round ' or 'base <m>: ', so after a passing gate it is empty for visual fix rows, and D9's full run after the narrow round would still cost a full gate every visual round. The user picked this reorder in question I6"
means = "send visual fix rounds through the narrow gate instead of the full list"

[[deviations]]
what = "The failed-last-pass report line is no longer printed inline; visual.md points at the line report.md gives"
why = "report.md is reworded by another task in flight, and an inline copy here would drift from its wording"
means = "reword every 'after round 2' to name the last pass"

[[deviations]]
what = "A disagreement decision binds the look entry's task (or the rendering rows) and the state's copied capture path"
why = "plan decide binds accept only task ids or existing paths (plan-store.md, binds), so a state name cannot be bound directly"
means = "plan decide binding the milestone's state"

[[tangential]]
kind = "debt"
area = "claude/skills/implement-v2-engine/references/gate.md"
summary = "gate.md and drain.md step 7 still gate whenever every row is done; they need to skip the gate after a visual fix round and to run the closing full gate visual.md now names, and the planned next-step printout (design/verbs.md, step 'gate' after visual fix rows) must say 'visual' there instead"
why = "the user picked the recapture-first order (I6); without these follow-ups the engine's routing files disagree with visual.md"

[[checks]]
command = "grep -qE 'pass `?r`? = 3' claude/skills/implement-v2-engine/references/visual.md"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"
```

## What changed

`claude/skills/implement-v2-engine/references/visual.md`:

- **Round cap.** Step 2 states it once: two fix rounds, passes `r` = 1 and 2 may mint, pass `r` = 3 is the last pass and mints nothing. The opener, the disagreement rule, the capture-failure count, the cap paragraph, the acceptance options and the report reference all name the last pass instead of "after round 2".
- **Narrow re-gating.** Question I6 asked how to re-gate visual fix rounds, since the narrow list is empty for them. The user picked "Recapture first, one full gate at the end (Recommended)". A visual fix round is now not gated: the next pass recaptures directly. The new section "The closing gate" runs the full gate once, when a visual fix row was added after the latest full run, before the commit. A failed closing gate goes through gate.md's narrow fix rounds, and then the pass runs again under the same round. Step 2's accepted-round skip, a done pass and the acceptance's last step all go through that section.
- **Recorded answers.** Step 7's "Recording the answer" records each disagreement answer with `plan decide --new` the moment it is given. Each answer is one row with class `look`, provenance `user-stated` and `surfaced = true`, and its decision opens `visual <id> round <r> <state>: `. Before asking, the pass reads those rows with `items list --array decision --where-prefix`, so a `/clear` or a later session does not ask again. Re-entry says the same.
- **Defect text.** Fix rows copy only the state, the class, a location cut to one 120-character line, and the inspector note path. The detail is read in the note, and a truncated index is read from the notes, never by a parser script.
- **v2-dialogue.** The acceptance section says both questions follow the skill: a picker, a preview of the captures and notes, the picked label as the reason with a note overriding it, and "Leave it uncommitted" as the leave-it option. Disagreements are batched up to four per call. The accept payload's `why` follows the same rule.

Question I6 was answered with the pick above. The follow-ups this order needs in gate.md, drain.md step 7 and the next-step printout are under tangential.
