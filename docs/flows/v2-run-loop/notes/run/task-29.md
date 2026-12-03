Status: done — plan Open, the draft list, elaboration and the layout step follow the v2-dialogue rule, and Open records the flow-store tracking answer once per project

```toml run-note
files_touched = [
  "claude/skills/plan-v2-engine/SKILL.md",
  "claude/skills/plan-v2-engine/references/open-and-challenge.md",
  "claude/skills/plan-v2-engine/references/elaborate.md",
  "claude/skills/plan-v2-engine/references/ui-layout.md",
]

[[deviations]]
what = "The draft list on re-entry offers at most four drafts. Starting a new plan is no longer an option: Other's text names the new work, and with no drafts the engine asks in plain chat"
why = "AskUserQuestion holds at most four options, and a 'start a new plan' option would need typing to be usable, which the v2-dialogue rule forbids"
means = "notes/questions-reports.md site list: 'start a new plan' becomes a chat prompt for the new work, or Other"

[[deviations]]
what = "elaborate.md states the CI-parity rule inline and links write-and-prove.md section 1 for the full rule, without a dedicated anchor"
why = "write-and-prove.md's CI rule belongs to a sibling task and is not written yet, so no anchor of its own exists to cite; #1-design resolves today"
means = "detail: 'as write-and-prove.md will say'"

[[deviations]]
what = "In ui-layout.md the recommended layout's label carries the marker, and the recorded pick drops it so the option name stays the file stem"
why = "ui-layout uses one name as file stem, option label and decision wording, and v2-dialogue rule 1 appends '(Recommended)' to the label"
means = ""

[[tangential]]
kind = "debt"
area = "claude/agents/plan-investigator.md"
summary = "The investigator body does not fix where the answer sits relative to the finding records: some notes place a sources block before a '## Answer' heading, others put the answer first"
why = "reading a note verdict and answer first is cheapest when the answer sits at a fixed place right after the Verdict line; a capped answer block, as context-budget.md proposes, would make that read reliable"

[[checks]]
command = "grep -q 'v2-dialogue' claude/skills/plan-v2-engine/SKILL.md"
result = "pass"

[[checks]]
command = "grep -q 'flowStoresTracked' claude/skills/plan-v2-engine/references/open-and-challenge.md"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"

[[checks]]
command = "tomlctl json set <scratch>/probe.json tomlctl.flowStoresTracked --json true --dry-run"
result = "pass"
```

## What changed

- `claude/skills/plan-v2-engine/SKILL.md`: a "Load the `v2-dialogue` skill first" paragraph at the top, in the same form as the implement engine's. The role rule cites it. The re-entry draft list stays in the picker (at most four drafts, freshest first) and ends "or pick Other and tell me the new work to plan". With no drafts, the engine asks in chat. An open run from another session is asked with "leave it running" recommended.
- `references/open-and-challenge.md`:
  - **Ignored paths.** The step reads `tomlctl.flowStoresTracked` from `.claude/settings.json` first. When it reads `true`, the check and its question are skipped. Otherwise the check runs as before. When the check prints nothing, or prints nothing once the user's ignore edit is made, `tomlctl json set .claude/settings.json tomlctl.flowStoresTracked --json true` records the answer. Nothing is recorded when the user stops, and `false` is never recorded at Open. The tracking question is a two-option pick: track the paths (recommended) or stop.
  - **Interview.** The interview is asked in plain chat, one open question per turn. Only sub-questions with known alternatives go through the picker.
  - **Read-back.** The read-back is one "Matches" / "Not quite" pick. A note on the pick or Other's text carries the correction. A bare "Not quite" is followed by one chat question.
  - **Investigator notes.** An `ok` note is read by its verdict and answer, and a finding record only when a decision rests on it.
  - **Other picks.** Surface items and the open-run ask cite the rule, mark the recommended option, and give a preview where the options differ.
- `references/elaborate.md`:
  - **Notes.** Notes are read verdict first.
  - **Stale decisions.** A "no" on a stale decision takes its reason from the picked label or description, and the user's note overrides it. No second ask.
  - **CI parity.** A new paragraph: when the elaboration adds or changes a gate, the engine reads the repo's CI definitions and proposes each uncovered step that the milestone touches as a gate. Adding it is recommended, and leaving it out is the leave-it option.
- `references/ui-layout.md`: the UI-call list and the layout questions cite the rule. Each marks its recommended option and ends with "or pick Other and tell me…". The UI-call list goes in a preview.

The `json set` syntax and its behaviour on a missing file or key were checked by a `--dry-run` against scratch files. It creates the path in both cases.
