Status: done — visual index bounds defects per state, escalations are trimmed and read by every consumer, and an errored all-ok visual index relaunches once

```toml run-note
files_touched = [
  "claude/workflows/implement-v2-visual.js",
  "claude/workflows/plan-v2-investigate.js",
  "claude/workflows/plan-v2-prove.js",
  "claude/workflows/tests/harness.test.mjs",
  "claude/workflows/tests/visual.test.mjs",
  "claude/skills/implement-v2-engine/references/visual.md",
  "claude/skills/plan-v2-engine/references/open-and-challenge.md",
  "claude/skills/plan-v2-engine/references/cold-read.md",
]

[[deviations]]
what = "Kept one defect per state (DEFECTS_PER_STATE = 1) at the existing 80/160 caps rather than lowering the caps to keep two"
why = "Two defects per state at lower caps (about 48/96) leaves roughly 7,800 characters with three capped escalations, too close to the 8,000 limit; one per state with defects_cut leaves wide margin, and the rest stays in the inspector note"
means = "the finding's fix: N per state, e.g. N=1 at these caps, or lower LOCATION_CHARS/DETAIL_CHARS"

[[deviations]]
what = "Planning-side escalations get no backlog route; each goes to an Unknown or Design input, a user question, or a 'for the record' report line"
why = "plan-v2-engine has no backlog-candidate step like the implement drain's finish.md step 8, and the planning session is attended, so a question to the user is the natural escalation route"
means = "the finding's fix: give each a place as drain.md's Escalations paragraph does"

[[deviations]]
what = "Edited claude/workflows/tests/visual.test.mjs, outside the task's files, and put the visual tests there rather than in harness.test.mjs"
why = "Its existing test asserted two defects per state, which the F86 bound changes; granted by request Q4"
means = ""

[[checks]]
command = "node --test claude/workflows/tests/harness.test.mjs"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"
```

## What changed

- `claude/workflows/implement-v2-visual.js`: each state's `defects` keeps its first `DEFECTS_PER_STATE` (1) entries, capped as before, and a new `defects_cut` key (0 by default on every entry) counts the rest. The header comment now names that bound and the test that checks it. An escalate is trimmed and a whitespace-only one is skipped. `script_version` is unchanged: the index only gains a key (D29).
- `claude/workflows/plan-v2-investigate.js`, `plan-v2-prove.js`: the escalation loops trim the text and skip a whitespace-only escalate, as implement-v2-milestone.js and plan-v2-review.js do.
- `claude/workflows/tests/harness.test.mjs`: loads plan-v2-investigate and plan-v2-prove. Two new tests check that a 400-char escalate comes back as one 300-char entry, a blank one is dropped, a missing one adds nothing, and `escalations` is the last key.
- `claude/workflows/tests/visual.test.mjs` (granted, request Q4): the cut-defect test now checks one defect kept per state with `defects_cut` counting the rest. The twelve-state limit test now returns three long defects per state and stays under 7,000 characters with three escalations. A new test checks that a blank escalate is dropped and a padded one is trimmed.
- `claude/skills/implement-v2-engine/references/visual.md`, section 6:
  - The index shape gains `defects_cut` and `escalations`. A state with cut defects has the rest read from its note when minting fix tasks or recording an acceptance.
  - A new **Escalations** paragraph sends each `{note, text}` to a fix-round input, a `needs_human` entry or a backlog candidate, and the report names it.
  - The table's errors row now goes to **Relaunch once**. **Relaunch once** treats an `ok` entry carrying `error`, and an all-ok index with non-empty `errors`, as unsettled. A second unsettled index goes to `needs_human` and mints nothing. Step 7 only ever reads an index with no `errors`.
- `claude/skills/plan-v2-engine/references/open-and-challenge.md` and `cold-read.md`: the index shapes gain `escalations`, and an **Escalations** paragraph gives each `{lens, text}` or `{milestone, text}` a place and names it in the report.

Request Q4: path `claude/workflows/tests/visual.test.mjs`, ruling granted.
