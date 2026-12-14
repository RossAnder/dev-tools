Status: done — the plan family's survey and store-check run plan check and tasks check over the flow, with no markdown branch

```toml run-note
files_touched = [
  "claude/skills/review-v2-engine/references/survey.md",
  "claude/skills/review-v2-lenses/checks/store-check.md",
  "claude/agents/review-surveyor.md",
]

[[deviations]]
what = "survey.md and review-surveyor.md say generically that a plan check reading a markdown plan's text is not run (fence says so; a verification check resolves none), instead of naming format-contract and break-set-baseline"
why = "the catalogue still lists both checks until milestone C deletes their files, so the surveyor still needs a rule for them under the milestone A binary; naming them would fail the survey.md accept check and leave a reference milestone C has to clean"
means = "detail: drop the format-contract and break-set-baseline rows"

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 17"
result = "pass"
```

## What changed

- `claude/skills/review-v2-engine/references/survey.md`: the plan family is described as reviewing a v2 flow only (no "flow mode" branch, no `plan:` path, no import). The built-in checks table loses the `format-contract` and `break-set-baseline` rows, and `store-check`'s row reads `plan check` and `tasks check`. The pack fence table drops `FORMAT CONTRACT` and `BREAK-SET BASELINE`; the carrier baselines row for `/review-plan-v2` is now every project check for `plan`; break-set wording in the key rule and the recording bullet is gone.
- `claude/skills/review-v2-lenses/checks/store-check.md`: Runs is now the two flow commands (`plan check`, `tasks check`), with a `not run` body when there is no flow. The import dry run, `tasks check --plan`, the `--scope` branch, and the markdown-only classes (`render/drift`, `plan/no-tasks`, importer `plan/…` meanings) are gone; `plan/…` classes now describe the record checks. The fence headings are `plan check:` and `tasks check:`. The `## v2 flow` section is kept, short, so the section layout stays as other check files have it.
- `claude/agents/review-surveyor.md`: `tasks import-plan --dry-run` is out of the read-verb list; the assignment's plan family carries a `flow: <slug>` line; step 7 runs only the two flow commands; step 8 drops the break-set ladder rule; steps 12 and 13 lose the flow-mode wording and the two retired fences. The `review-v2-store-writer` shared block (which still mentions `tasks import-plan`) is untouched, per the constraint.
