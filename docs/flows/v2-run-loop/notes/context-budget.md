Verdict: Every v2 run path loads 158K to 266K chars of procedure, and the one cut that helps every path is the 49K `tomlctl` SKILL.md (claude/skills/tomlctl/SKILL.md:106 and :229 hold 24.6K of output-option and capability tables). Notes run 8K to 20K and are read whole except at the implement drain. `plan stage` gives runs past approval only `plan drift` or `none` (tomlctl/src/plan/stage.rs:184-190), so a next-step printout would add the step inside the milestone and the reference to read.

## Answer

All figures are `wc -c` at HEAD 2c3bef58. A reference counts as loaded when the engine's step table sends the orchestrator to it on that path, since the Read tool takes the whole file.

| Path | Always loaded | Total | Only some branches need |
|---|---|---|---|
| plan-v2 (standard, not UI, review skipped) | carrier 3,739 + SKILL 14,053 + open-and-challenge 26,117 + write-and-prove 46,210 + approve 16,307 + tomlctl SKILL 49,170 + commit-conventions 11,606 | **167,202** | Review step: review-v2-engine SKILL 24,885 + plan-flow 31,715 (+56,600). UI milestone: ui-layout 12,951 + ui-capture 8,876. Elaborate: elaborate.md 26,275 |
| implement-v2, one milestone with no branches | carrier 4,726 + SKILL 24,505 + run-milestone 32,507 + drain 30,820 + gate 21,308 + finish 16,464 + report 8,830 + tomlctl 49,170 + commit-conventions 11,606 | **199,936** | visual 24,092 + ui-capture 18,753; apply-rows 25,365; requests 14,525; questions 8,423 + flow-contract-user-inputs 15,639; backlog-capture 23,566 on a tangential |
| apply-v2 into an existing flow (hands off to implement-v2-engine in the same session, apply SKILL step 9) | carrier 4,004 + apply SKILL 24,693 + tomlctl 49,170 + commit-conventions 11,606 + implement engine 134,434 + apply-rows 25,365 | **249,272** | new flow: approve.md 16,307 (265,579) |
| review-v2 code or perf | carrier 5,935 + SKILL 24,885 + survey 14,527 + compose 21,885 + agent-waves 15,649 + triage-and-close 22,220 + tomlctl 49,170 + flow-contract-flow-context 3,894 | **158,165** | plan family, markdown mode: review-plan-v2 carrier 16,299 plus flow-contract-task-store 67,087; flow mode: plan-flow 31,715; measurement.md 24,531 is on no run path |

My apply total is higher than R11's "~180K" because it counts the tomlctl and commit-conventions skills. Without those two, apply is 188,496, close to R11's figure.

Where a split by branch would cut most, largest first:

1. **tomlctl SKILL.md, 49,170, on every path.** "Output options" (14,550) and "Feature-gate with `tomlctl capabilities`" (10,085) are lookup tables. Pre-flight now runs `capabilities --require`, so it does not read those tables. Moving both into `references/` cuts about 24K from every run. The guidance canon (3,458) and Quick Reference (7,961) stay.
2. **write-and-prove.md, 46,210.** Design (14,761) and Write (9,829) run on every plan. Prove (19,465) holds the cold-read launch, results and relaunch (about 12K), and those parts are skipped at `--depth quick` and for a plan of a few deep tasks. Split it into write.md and prove.md, with the cold read in a file of its own.
3. **implement-v2 failure branches inside files that are always read.** Drain §6 Replan (11,316) is needed only when a row is not `done` or carries deviations or a handover. gate.md's fix rounds, rerun at base and past-last-round parts (about 6.4K) are needed only after a failed gate. SKILL.md's Re-entry section (6,045) matters only when the flow has state to settle. Together these cut about 23K from a clean milestone. The engine already splits visual, apply-rows, requests and questions this way (SKILL.md:75, "A milestone with no apply row reads none of it"), so that split is the precedent.
4. **review agent-waves.md, 15,649.** Its "When the fallback fires" and "Dispatch rules" sections (about 3.7K) are fallback-only on the Workflow path. Survey needs only the surveyor prompt. This is a small cut.

## Notes

Sizes across all 14 flows in docs/flows/ (my count):

| Note kind | Count | Median | Max |
|---|---|---|---|
| Investigator | 64 | 13,737 | 20,072 |
| Cold read | 26 | 9,725 | 12,902 |
| Structure challenge | 11 | 15,080 | 18,686 |

No note in this repo reaches R11's 35–43K. That figure must come from the apf/rdk repos, and this tree cannot check it. Per flow, the investigator notes total 38K to 125K.

How each engine reads them:

- **plan-v2 Investigate** reads each `ok` note whole (open-and-challenge.md:108, "Read it"). Line 118 then says "Read each note's verdict", but the fan-out index already carries `verdict` (line 104).
- **plan-v2 Prove** reads every point of every cold read (write-and-prove.md:337 and :365). The index already carries the `unactionable` and `false_premises` counts (line 333).
- **Elaborate** reads "the notes" with no narrowing (elaborate.md:39).
- **implement-v2 drain** reads a run note whole only when the row is not `done` or carries deviations or a handover (drain.md:42). This is the model for the others.
- **review-v2 and apply-v2** read no notes, because they are store-based.

## Next-step printout

On an approved plan, `next` is `none` for approved or done and `plan drift` for running. The only exceptions are an open run and a brief change (stage.rs:184-205; plan-engine.md:24).

**implement-v2.** Re-entry is put together by hand from `plan stage`, `plan view --for digest --select stage_inputs.runs`, `plan emit schedule`, row statuses, `[[gate_accept]]`/`[[visual_accept]]` rows and unapplied requests (implement SKILL.md:93 onward). `plan emit schedule` already gives the pick and the `unstamped`/`parked` states (plan-engine.md:104). A printout would add three things:

- the settle order: an open run with its kind and session, then unstamped, parked, unapplied-request and failed rows;
- the step inside the picked milestone: premises, launch, drain, reproduce round n, settle drain, gate round n of 2, visual round n, commit, or reconcile;
- the reference that step needs, so the orchestrator loads only that branch.

**review-v2 (code family).** There is no store-derived position and no re-entry section. Plan-flow derives the stage by hand from `profile.md`, cells and unsealed cells (plan-flow.md:135). A `review` next verb would turn that into one call.

**apply-v2.** Re-entry (SKILL Re-entry, 2,122 chars) infers steps 3 to 8 from whether the flow exists, the milestone was added, rows were scheduled and the flow was approved. After step 9 it is implement's printout.

## Findings

- **Library/API or file**: claude/skills/tomlctl/SKILL.md:106 `## Output options`, :229 `## Feature-gate with tomlctl capabilities`
- **Source**: awk section-size count over the file; grep for `capabilities --require` in review-v2-engine/SKILL.md (Stage 0 step 2)
- **Evidence-grade**: high
- **Finding**: The 49K tomlctl skill loads on every v2 path. Moving the two lookup sections (24.6K) into references is the largest cut that applies to every path.
- **Details**: Section sizes are Output options 14,550 and Feature-gate 10,085, against a file total of 49,170. Every v2 engine's Rule 1 or Stage 0 invokes this skill before the first `tomlctl` call. Pre-flight now uses `capabilities --require <list>`, which does not need the feature table.
- **Counter**: The cut fails if a carrier or engine step needs the per-feature table or output-option detail inline at a point where a reference read would not happen. I checked the engines' rule text, not every orchestrator call.
- **Impact on plan / report**: This is the first split to plan. Its files are tomlctl/SKILL.md and a new reference. The command_lint and skill gates over carrier text may need updating.

- **Library/API or file**: claude/skills/plan-v2-engine/references/write-and-prove.md:257 `## 4. Prove`
- **Source**: subsection size count; SKILL.md step table, Prove row ("the cold read for a plan of a few deep tasks, or `--depth quick`" skipped)
- **Evidence-grade**: high
- **Finding**: write-and-prove.md (46K) is the largest single reference. Splitting Prove, with the cold read in a file of its own, saves about 12–19K on plans that skip the cold read, and saves it from the Design and Write turns in every plan.
- **Details**: Design is 14,761 chars, Write 9,829 and Prove 19,465. Inside Prove, the cold-read launch is 4,055, applying the results 3,865, and the relaunch plus the remainder about 4K. elaborate.md links to sections of this file, "Apply the results" and "Relaunch", so the split must keep those anchors.
- **Counter**: The saving shrinks if the orchestrator reads the file once and keeps it through every step, as one session usually does.
- **Impact on plan / report**: It touches plan-v2-engine SKILL.md, write-and-prove.md, the new prove reference and elaborate.md's links.

- **Library/API or file**: claude/skills/implement-v2-engine/references/drain.md:164 `## 6. Replan`; gate.md fix-round sections; SKILL.md:93 `## Re-entry`
- **Source**: section size count; drain.md:42 (which notes are read)
- **Evidence-grade**: medium (the size is certain; how often the clean branch occurs in runs is not measured)
- **Finding**: A clean milestone still loads about 23K of failure handling: Replan 11,316, gate fix rounds about 6.4K and Re-entry 6,045. Splitting them follows the engine's own visual and apply-rows precedent.
- **Details**: SKILL.md:75 already says a milestone with no apply row reads none of apply-rows.md. The same rule could hold for a drain where every row is `done` with no deviations and no handover, and for a gate that passed in round 1.
- **Counter**: The cut is worth little if most real milestones hit a failed row or a failed gate. `plan run gate` and the attempts in the plan store would settle that rate.
- **Impact on plan / report**: It touches drain.md, gate.md, implement SKILL.md and two new references.

- **Library/API or file**: claude/skills/plan-v2-engine/references/open-and-challenge.md:108; write-and-prove.md:337, :365; elaborate.md:39
- **Source**: the files at those lines; note-size stats over docs/flows/*/notes/
- **Evidence-grade**: high
- **Finding**: The plan engine reads every investigator and cold-read note whole, though the fan-out index already returns `verdict` and the cold-read counts. The implement drain (drain.md:42) shows the selective-read rule that could replace this.
- **Details**: There are 64 investigator notes (median 13.7K, max 20K) and 26 cold reads (median 9.7K). One flow's investigate step reads 38–125K of notes. R11's 35–43K-per-note figure does not reproduce in this repo.
- **Counter**: The finding is moot if the decisions at Surface and Design genuinely need each note's full finding records. open-and-challenge.md:118 already sends the orchestrator to the source for any fact a decision rests on, which makes a whole-note read partly redundant.
- **Impact on plan / report**: Change the `ok` row to "read the verdict and answer, then a record only when a decision rests on it". Optionally make the investigator note's answer block a capped summary. It touches open-and-challenge.md, write-and-prove.md, elaborate.md and possibly claude/agents/plan-investigator.md.

- **Library/API or file**: tomlctl/src/plan/stage.rs:184-190 `assess`
- **Source**: the file; plan-engine.md:24 and :104; implement SKILL.md:93; review-v2-engine plan-flow.md:135
- **Evidence-grade**: high
- **Finding**: Past approval, `next` is fixed at `none` or `plan drift`. A next-step printout would add the settle order, the step inside the milestone with its round, and the reference to read. For review it would add a code-family position the engine has no verb for today. `needs-plan`
- **Details**: `emit schedule` already gives the pick and the `unstamped`/`parked` states, so the printout's new content is the step inside the milestone (premises, launch, drain, reproduce, settle, gate n/2, visual n, commit, reconcile) and the branch reference. Review re-entry is inferred by hand from `profile.md`, cells and unsealed cells.
- **Counter**: The printout adds little if implement re-entry is rare and the orchestrator already knows its step from its own turn history, since each invocation is attended.
- **Impact on plan / report**: A new `plan` leaf, and possibly a `review run next` leaf. Each needs its capability name, a dispatch-test row, an output_options case, and engine re-entry text to cite it.

Coverage: I read the step tables, rules, re-entry and reference lists of plan-v2-engine, implement-v2-engine, apply-v2-engine and review-v2-engine SKILL.md in full, plus tomlctl stage.rs:150-219 and plan-engine.md `plan stage` and `plan emit schedule`. I size-counted every engine file, the carriers, the support skills and all docs/flows notes. I did not size run notes under notes/run/: that count timed out. Ruled out: review-v2-method, which is the agents' skill, not the orchestrator's. Also ruled out: the tomlctl references, which are read on demand rather than per path. I left them out of the totals.

```toml sources
read_at = "2c3bef587bdd23fe1941e58da78365d8990341ca"
dirty = []

[[source]]
path = "tomlctl/src/plan/stage.rs"
line = 184
claim = "approved/done next is none, running next is plan drift"

[[source]]
path = "claude/skills/tomlctl/SKILL.md"
line = 106
claim = "Output options section (14,550 chars) and Feature-gate section at :229 (10,085)"

[[source]]
path = "claude/skills/tomlctl/references/plan-engine.md"
line = 24
claim = "plan stage next hints and stages"

[[source]]
path = "claude/skills/tomlctl/references/plan-engine.md"
line = 104
claim = "emit schedule already reports pick, unstamped, parked"

[[source]]
path = "claude/skills/plan-v2-engine/SKILL.md"
line = 51
claim = "plan step table maps steps to references"

[[source]]
path = "claude/skills/plan-v2-engine/references/open-and-challenge.md"
line = 108
claim = "ok investigator note is read whole; index carries verdict at :104"

[[source]]
path = "claude/skills/plan-v2-engine/references/write-and-prove.md"
line = 365
claim = "every point of every cold-read note is read"

[[source]]
path = "claude/skills/plan-v2-engine/references/elaborate.md"
line = 39
claim = "elaboration reads the notes unnarrowed"

[[source]]
path = "claude/skills/implement-v2-engine/SKILL.md"
line = 75
claim = "branch-only references precedent (apply-rows, visual)"

[[source]]
path = "claude/skills/implement-v2-engine/SKILL.md"
line = 93
claim = "re-entry assembled by hand from several reads"

[[source]]
path = "claude/skills/implement-v2-engine/references/drain.md"
line = 42
claim = "drain reads a run note whole only on non-done, deviations or handover"

[[source]]
path = "claude/skills/apply-v2-engine/SKILL.md"
line = 211
claim = "apply invokes implement-v2-engine in the same session"

[[source]]
path = "claude/skills/review-v2-engine/SKILL.md"
line = 63
claim = "review stage table and references"

[[source]]
path = "claude/skills/review-v2-engine/references/plan-flow.md"
line = 135
claim = "review re-entry stage inferred by hand from profile.md and cells"

[[source]]
path = "docs/ideas/v2-usage-audit-2026-12.md"
line = 39
claim = "R11 statement of context pressure"
```
