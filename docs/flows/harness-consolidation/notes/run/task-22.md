Status: done — plan-executor and review-sweeper now work only on a flow's records; no markdown-plan path remains.

```toml run-note
files_touched = ["claude/agents/plan-executor.md", "claude/agents/review-sweeper.md"]

[[deviations]]
what = "Kept the `v2` wording and the `review-v2-method` name in both agents"
why = "Milestone B renames nothing, `-v2` names included; the survey's rename items belong to the later rename milestone"
means = "survey-2 work list for both agents"

[[deviations]]
what = "Left the review-v2-store-writer block untouched, including its `tasks import-plan` clause"
why = "Task constraint: milestone C edits that shared block across all its carriers"
means = "survey-2 work list, store-writer block item"

[[deviations]]
what = "plan-executor's PRIOR read now lists per record file (`tasks.toml`, `plan.toml`) instead of `--in <the plan's path>`"
why = "Plan rows in flow mode carry the record file as `file`; plan-records.md's PRIOR section builds PRIOR per record file, and the cell's slice holds task refs, not paths"
means = "none stated; filled from claude/skills/review-v2-method/references/plan-records.md"

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 22"
result = "pass"
```

## What changed

- `claude/agents/plan-executor.md`: the description and opening describe a worker's context (brief, design, worker view) rather than the plan's preamble. The assignment section uses `--slug` only, reads only the `STORE CHECK` fence (FORMAT CONTRACT is markdown-only), and drops the `plan_documents` multi-document path. "Hold a worker's context" keeps only the flow path: brief.md and design/*.md, ref-to-id mapping, then `tomlctl plan view --for worker`. The dry-run checklist is re-anchored to the worker view's fields (action, detail, outcome, constraints, accept checks, premises, means, files, effort). The markdown row anchoring (`plan_section`, `anchor_old`) is gone; rows carry `target`/`expect`/`new` per plan-records.md.
- `claude/agents/review-sweeper.md`: step 9 drops the markdown plan-row sentences. The `target`/`expect`/`new` form is now the only plan-row shape, introduced as "On a plan review".

The accept grep passes, and the task check passed 3 of 3.
