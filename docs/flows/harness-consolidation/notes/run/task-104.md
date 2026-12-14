Status: done — plan engine and dialogue skills name only the plain commands, skills, Workflows, stores, flags and keys

```toml run-note
files_touched = [
  "claude/skills/dialogue/SKILL.md",
  "claude/skills/plan-engine/SKILL.md",
  "claude/skills/plan-engine/references/approve.md",
  "claude/skills/plan-engine/references/cold-read.md",
  "claude/skills/plan-engine/references/elaborate.md",
  "claude/skills/plan-engine/references/open-and-challenge.md",
  "claude/skills/plan-engine/references/ui-layout.md",
  "claude/skills/plan-engine/references/write-and-prove.md",
]

[[deviations]]
what = "The pointer to docs/design/v2-planning.md in open-and-challenge.md's Budget paragraph now reads 'the planning design note under docs/design/', with no file name"
why = "The file kept its name, and the accept check rejects any \\bv2\\b token. Renaming the doc is outside this task's files"
means = "survey-1 section 0 rename map"

[[tangential]]
kind = "debt"
area = "docs/design/v2-planning.md"
summary = "The planning design doc still carries v2 in its file name, so prose that wants to cite it by path cannot pass a no-v2 sweep"
why = "A follow-up rename to a plain name would let the plan engine cite it by path again"

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 104"
result = "pass"
```

## What changed

This is a restart. The first attempt's edits were already in place and I kept them. They change names and wording only. No step of the procedure changed.

- `claude/skills/dialogue/SKILL.md`: the description and title now say flow orchestrator, flow carriers and Dialogue. The per-kind table rows now name implement, plan, review and apply.
- `claude/skills/plan-engine/SKILL.md`: now names `/plan`, the `dialogue` and `review-engine` skills, the Workflows `plan-investigate`, `plan-prove` and `plan-review`, and `/implement`.
- `references/approve.md`: now names `dialogue`, `review-engine`, `/plan`, `--workflow plan-review` and `/implement <slug>`.
- `references/cold-read.md`: now names `plan-prove` and uses `tasks list --where milestone=<milestone>`.
- `references/elaborate.md`: now names `/plan`, `/implement` and `plan-prove`. It uses `--where milestone=` and gives `milestone = "<id>"` in the example rows. It names `[[milestones]]` and the `milestone/invalid-cut` class, and links `../../implement-engine/references/gate-fix.md`.
- `references/open-and-challenge.md`: now names `dialogue`, `review-engine`, `plan-engine`, `plan-investigate`, `plan-prove` and `/implement`. The design-doc pointer changed as the deviation above records.
- `references/write-and-prove.md`: now names `dialogue` and `/implement`. It links the `implement-engine` SKILL.md and run-milestone.md, uses `milestone` as the row field, and names `claude/commands/implement.md`.
- `references/ui-layout.md`: now names `dialogue`.

The first attempt failed only because the task check's `cli::dispatch::tests` subset failed on files other rows held, mid-sweep. Those rows have since landed. On this run the task check passes both checks (the dispatch subset and the accept check), so the links and class names here match the source.
