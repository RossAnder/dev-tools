Status: done — /apply-v2 with no ids applies the newest code or perf run's triage picks, and its close lists what got fixed

```toml run-note
files_touched = ["claude/skills/apply-v2-engine/SKILL.md"]

[[deviations]]
what = "The close reads each selected finding's status with `review show --for orchestrator --template '{id} {status}: {summary}'` and drops `review stats --apply` from the close entirely, rather than keeping the stats under For the record"
why = "The task says the close lists what was fixed instead of review stats; the per-lens stats carry tier and field vocabulary the report rule keeps out of prose. Keeping them under For the record was the alternative, at the cost of a longer close"
means = "action: print the close in the report shape listing what was fixed instead of review stats"

[[deviations]]
what = "A no-ids run reads only the newest finished code or perf run, and stops when that run has no picks rather than falling back to an older run's picks"
why = "Design verbs.md#apply-picks says so; a newer triage that picked nothing is the user's answer, and an older run's picks may be stale. Triage-and-close step 4 already names explicit ids when picks span runs"
means = "design/verbs.md#apply-picks"

[[deviations]]
what = "Step 8 now says to skip approve.md section 8 outright; the v1-carrier block prints once, after the step 10 close, only when step 8 approved a new flow in this invocation"
why = "The report rule prints a warning block once per invocation; apply already skipped approve.md section 3, so section 8 would otherwise be the second print site"
means = "action: print the v1-carrier warning once"

[[checks]]
command = "grep -q 'apply_picks' claude/skills/apply-v2-engine/SKILL.md"
result = "pass"

[[checks]]
command = "grep -q 'apply_picks' claude/skills/tomlctl/references/review-runs.md && grep -q -- '--picks' claude/skills/review-v2-engine/references/triage-and-close.md && grep -q 'apply_picks' claude/skills/apply-v2-engine/SKILL.md"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"
```

## What changed

`claude/skills/apply-v2-engine/SKILL.md`:

- **v2-dialogue.** A "Load the `v2-dialogue` skill first" paragraph after the intro, as the plan and implement engines have.
- **Arguments.** `<finding ids>` and `--all` are now at most one. With neither, a new "The last triage's picks" paragraph reads `review run list --finished --select id,family,apply_picks --lines`, takes the last `code` or `perf` run, stops as before when its `apply_picks` is null or empty, and otherwise names the picked ids with their summaries (`review show --for orchestrator --template '{id}: {summary}'`) before step 1, then goes on without asking. Later steps, the rule 3 `--reason` included, use those ids. I checked the `run list` and `review show` shapes against the installed binary on an existing store. `apply_task` is not in the orchestrator projection, so the templates use only `id`, `status` and `summary`.
- **Step 2.** The unfinished-plan question is now one `AskUserQuestion` pick shaped by `v2-dialogue`: recommended first, stop as the leave-it option, and a dismissed or empty answer treated as stop. Its report states reasons in the user's terms, with ids trailing.
- **Step 3.** Gate commands come from each directory's `CLAUDE.md`, or its `AGENTS.md` when it has no `CLAUDE.md` (D12). The stop message names "the instructions files read".
- **Step 6.** Its report prints rows in the user's terms, with ids trailing. The field names in the step now only say what to read.
- **Step 8.** Skips approve.md section 8.
- **Step 10.** `review stats --apply` is replaced by a per-finding status read and a close in the report shape: opener; Built (resolved findings); Needs you (still scheduled, held or refused); Decided for you (resolved gates, and that the picks came from the last triage); Next; For the record (the new flow and milestone ids). The v1-carrier block prints once, after the close.

The carrier `claude/commands/apply-v2.md` already holds the no-ids binding and the `review_apply_picks` capability (another task's work), so I needed no other file.
