# Procedure loaded per run path, before and after

Measured 2026-12-04. The run paths and the files each loads are those of `notes/context-budget.md`.

- **Before**: `git show 2c3bef58:<path> | wc -c`. A file that did not exist then counts 0. These differ a little from the note's figures, which were taken at the same commit with `wc -c` on the working tree.
- **After**: `wc -c < <path>` at the working tree. Every path now also loads `claude/skills/v2-dialogue/SKILL.md` (4,911).
- A reference counts as loaded when the engine's step table sends the orchestrator to it on that path. Files read only on a branch (replan, gate-fix, reentry, the cold read, visual, requests, questions) are listed apart and are not in the path total.

Paths under `claude/skills/` are written relative to it; carriers are `claude/commands/<name>.md`.

## plan-v2, standard (no UI milestone, review skipped)

| File | Before | After |
|---|---|---|
| claude/commands/plan-v2.md | 3,739 | 4,044 |
| plan-v2-engine/SKILL.md | 13,942 | 15,136 |
| plan-v2-engine/references/open-and-challenge.md | 25,843 | 28,020 |
| plan-v2-engine/references/write-and-prove.md | 45,707 | 28,448 |
| plan-v2-engine/references/prove.md | 0 | 11,254 |
| plan-v2-engine/references/approve.md | 16,104 | 19,769 |
| tomlctl/SKILL.md | 48,834 | 26,521 |
| commit-conventions/SKILL.md | 11,416 | 11,606 |
| v2-dialogue/SKILL.md | 0 | 4,911 |
| **Total** | **165,585** | **149,709** |

The cold read has its own file now: `plan-v2-engine/references/cold-read.md` (before 0, after 9,550), read only when Prove launches it. A plan that runs it loads 159,259, against 165,585 before. Net change: down 15,876 without the cold read, down 6,326 with it. open-and-challenge.md, approve.md and the carrier and SKILL.md grew.

## implement-v2, one milestone with no branches

| File | Before | After |
|---|---|---|
| claude/commands/implement-v2.md | 4,726 | 5,850 |
| implement-v2-engine/SKILL.md | 24,378 | 22,222 |
| implement-v2-engine/references/run-milestone.md | 32,507 | 35,211 |
| implement-v2-engine/references/drain.md | 30,473 | 26,405 |
| implement-v2-engine/references/gate.md | 21,308 | 13,017 |
| implement-v2-engine/references/finish.md | 16,464 | 17,934 |
| implement-v2-engine/references/report.md | 8,726 | 12,601 |
| tomlctl/SKILL.md | 48,834 | 26,521 |
| commit-conventions/SKILL.md | 11,416 | 11,606 |
| v2-dialogue/SKILL.md | 0 | 4,911 |
| **Total** | **198,832** | **176,278** |

Branch-only now, loaded when the branch is taken: replan.md 11,529 (a row not `done` or a replan input), gate-fix.md 16,652 (a failed gate block), reentry.md 8,402 (`plan next` lists a `settle` entry). Their text was in drain.md, gate.md and SKILL.md before. Net change: down 22,554. run-milestone.md, finish.md, report.md and the carrier grew.

## apply-v2, into an existing flow

It hands off to the implement engine in the same session, so the engine files (without the implement carrier) are included.

| File | Before | After |
|---|---|---|
| claude/commands/apply-v2.md | 4,004 | 5,716 |
| apply-v2-engine/SKILL.md | 24,445 | 27,658 |
| tomlctl/SKILL.md | 48,834 | 26,521 |
| commit-conventions/SKILL.md | 11,416 | 11,606 |
| v2-dialogue/SKILL.md | 0 | 4,911 |
| implement-v2-engine SKILL, run-milestone, drain, gate, finish, report | 133,856 | 127,390 |
| implement-v2-engine/references/apply-rows.md | 25,365 | 25,806 |
| **Total** | **247,920** | **229,608** |

Net change: down 18,312. The apply carrier, the apply SKILL.md and apply-rows.md grew.

## review-v2, code or perf

| File | Before | After |
|---|---|---|
| claude/commands/review-v2.md | 5,935 | 6,179 |
| review-v2-engine/SKILL.md | 24,885 | 25,039 |
| review-v2-engine/references/survey.md | 14,378 | 14,594 |
| review-v2-engine/references/compose.md | 21,668 | 22,604 |
| review-v2-engine/references/agent-waves.md | 15,476 | 15,890 |
| review-v2-engine/references/triage-and-close.md | 22,017 | 27,805 |
| tomlctl/SKILL.md | 48,834 | 26,521 |
| flow-contract-flow-context/SKILL.md | 3,844 | 3,894 |
| v2-dialogue/SKILL.md | 0 | 4,911 |
| **Total** | **157,037** | **147,437** |

Net change: down 9,600. Every review file grew, triage-and-close.md most (5,788); the saving is all in the tomlctl skill.

## Command that produced each number

```bash
B=2c3bef58
for f in <paths above>; do
  echo "$f | $(git show $B:$f | wc -c) | $(wc -c < $f)"
done
```

The `git show 2c3bef58:<path> | wc -c` call gives the before column and `wc -c < <path>` the after column, both from the repository root on 2026-12-04. Totals are the sums of the rows.
