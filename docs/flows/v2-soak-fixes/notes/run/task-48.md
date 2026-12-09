Status: done — conditional sections of drain.md, finish.md and plan-flow.md moved behind triggers; requests.md read gated on a request for the run

```toml run-note
files_touched = [
  "claude/skills/implement-v2-engine/references/drain.md",
  "claude/skills/implement-v2-engine/references/drain-leftovers.md",
  "claude/skills/implement-v2-engine/references/finish.md",
  "claude/skills/implement-v2-engine/references/finish-reentry.md",
  "claude/skills/implement-v2-engine/references/run-milestone.md",
  "claude/skills/implement-v2-engine/SKILL.md",
  "claude/skills/review-v2-engine/references/plan-flow.md",
  "claude/skills/review-v2-engine/references/plan-flow-after.md",
  "claude/skills/plan-v2-engine/SKILL.md",
]

[[deviations]]
what = "drain.md keeps a short stub for 'The attempts' that still runs `plan run notes` and names the keys it prints; only the key table, the problem-to-report rule, the entries read and the checks mapping moved"
why = "Recording the attempts runs on every drain, so the command cannot sit behind a trigger; only its interpretation is conditional"
means = "move drain.md's attempts section into drain-leftovers.md"

[[deviations]]
what = "Each drain and finish stub keeps the cheap read that decides its trigger (the done-attempts checks list, commit-notes, the two in-progress lists, an attempts tangential/sources list), so the trigger is a command's output rather than a judgement"
why = "A trigger has to be decidable without reading the moved section"
means = "each read only when its trigger fires"

[[deviations]]
what = "drain.md's 'Parked rows at the next invocation' stub is kept, pointing straight at finish-reentry.md; only the step 7 to 11 stubs were deleted, and the file's opening paragraph now maps steps 7 to 11 to gate.md and finish.md"
why = "questions.md and run-milestone.md cite that drain.md section by name, and apply-rows.md, visual.md and questions.md still cite drain.md steps 8 to 10, which the opening paragraph now resolves"
means = "delete drain.md's step 7-11 stubs"

[[deviations]]
what = "The requests.md gate lists every request of the run, applied or not (`plan request list --where run_id=<run_id>`), not only unapplied ones"
why = "A worker that wrote `plan request applied` itself must still be caught by requests.md's ruling audit, and its request reads applied"
means = "gate requests.md on plan request list showing a request for the run"

[[tangential]]
kind = "debt"
area = "claude/skills/implement-v2-engine/references"
summary = "apply-rows.md, visual.md and questions.md still cite drain.md steps 7 to 10 and drain.md's parked-rows section, which now live in gate.md, finish.md and finish-reentry.md"
why = "The pointers resolve through drain.md's opening paragraph and stub, but cost an extra hop; repointing them needs files this task did not hold"

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 48"
result = "pass"
```

## What changed

- `implement-v2-engine/references/drain.md`: "The attempts", "Done rows whose check failed", "Required checks left not run" and step 4 "Rows left in progress" became stubs, each with the read that decides its trigger and a link to `drain-leftovers.md`. Step 5a now lists the run's requests first and reads `requests.md` only when that prints one. The step 7 to 11 stubs are deleted and the opening paragraph maps those steps. The parked-rows stub points at `finish-reentry.md`. Size 32020 to 26837 bytes (CRLF working copy).
- `implement-v2-engine/references/drain-leftovers.md` (new): the moved text, each section opening with its trigger.
- `implement-v2-engine/references/finish.md`: step 8 (tangential and sources), step 9 (handovers), "Stamping on re-entry" and "Parked rows at the next invocation" became trigger stubs linking to `finish-reentry.md`. `<run_id>` is now defined in its preamble. Size 20200 to 12773 bytes.
- `implement-v2-engine/references/finish-reentry.md` (new): the moved sections, unchanged apart from cross-file links.
- `implement-v2-engine/references/run-milestone.md`: the parked re-ask pointer now goes to `finish-reentry.md`, and the commit-paths pointer goes to `finish.md` step 10.
- `implement-v2-engine/SKILL.md`: the drain row gates `requests.md` on a request for the run and names `drain-leftovers.md`. The tangential and handover rows name `finish-reentry.md` with their triggers. The reference index lists both new files and says when `requests.md` is read.
- `review-v2-engine/references/plan-flow.md`: sections 10 to 13 became trigger stubs and the Contents list marks them, so the pointers from review-plan-v2.md and approve.md to sections 10 to 12 still land on a heading. The escalation cut now reads 2000 characters. The user-tier and question-tier questions no longer give options a preview, and put the current and proposed values in the question text instead. Size 35433 to 26682 bytes.
- `review-v2-engine/references/plan-flow-after.md` (new): sections 10 to 13 byte for byte (diffed against the original), under a preamble that says section numbers 1 to 9 are plan-flow.md's.
- `plan-v2-engine/SKILL.md`: the Review row and the open-run rule point at `plan-flow-after.md` for sections 10 to 13.

The task check passed (2 checks).
