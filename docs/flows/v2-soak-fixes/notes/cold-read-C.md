Verdict: a worker could carry out most of milestone C as written, but 6 points stop it: 3 unactionable (tasks 41, 44, 48) and 3 false premises (tasks 42, 47, 49).

```toml sources
read_at = "cad29023c8a9b96f822aac007d7d1fd84a8fbf44"
dirty = [".claude/flows/v2-soak-fixes/tasks.toml"]

[[source]]
path = "claude/workflows/tests/harness.test.mjs"
line = 164
claim = "the 300-character escalation cut is asserted at lines 164-169, 342, 363, 378 and 720-728, five tests rather than two"

[[source]]
path = "claude/skills/review-v2-engine/SKILL.md"
line = 98
claim = "the flow-bound run's hand rule for base and head lives in Stage 1 of the review engine SKILL.md, outside task 47's files"

[[source]]
path = "claude/skills/review-v2-engine/SKILL.md"
line = 75
claim = "the review engine's capabilities --require list lives in SKILL.md stage 0, not in the review-v2 carrier"

[[source]]
path = "claude/commands/review-v2.md"
claim = "holds no capabilities --require line (rg count 0), unlike implement-v2.md, apply-v2.md and plan-v2.md"

[[source]]
path = "claude/agents/plan-worker-deep.md"
line = 96
claim = "the worker body says a reproducer row runs with no other row in flight, so the build is the worker's alone; this depends on the exclusive slot that task 41 removes"

[[source]]
path = "claude/workflows/implement-v2-milestone.js"
line = 317
claim = "the exclusive builds slot named by task 41's check and D10 exists at line 317"

[[source]]
path = "claude/skills/implement-v2-engine/SKILL.md"
line = 58
claim = "the step table tells the orchestrator to read requests.md for step 5a with no gate; this file is not in task 48's files"

[[source]]
path = "claude/skills/implement-v2-engine/SKILL.md"
line = 74
claim = "the reference index describes drain.md and finish.md contents that task 48 moves out"

[[source]]
path = "claude/commands/plan-v2.md"
line = 3
claim = "the carrier's argument-hint and flag table have no --add-milestone, and no milestone C task owns adding it"

[[source]]
path = "claude/agents/ui-inspector.md"
line = 69
claim = "agent bodies (ui-inspector, plan-worker-lite/deep line 176, plan-review-lead line 42) still say 300 characters, and no task updates them"

[[source]]
path = "claude/skills/v2-dialogue/SKILL.md"
line = 22
claim = "rule 3 is the preview instruction task 36 removes; rule 8 is Platform limits"

[[source]]
path = "claude/skills/implement-v2-engine/references/gate-fix.md"
line = 121
claim = "rounds are counted today by --where-prefix reason=gate, so task 38's check can tell the old text from the new"

[[source]]
path = "claude/skills/plan-v2-engine/scripts/fanout-check.sh"
line = 52
claim = "the backlog store is excluded only when --exclude is given, which task 45 changes"

[[source]]
path = ".claude/flows/v2-soak-fixes/tasks.toml"
line = 2515
claim = "milestone B registers the capability names (flow_tracking, plan_drain, review_flow_bounds and the others) that task 49 consumes"
```

## Unactionable

1. **Task 41: what the reproducer's isolation becomes.** The Action says to "drop the exclusive builds slot and count builds tasks against a build cap". The shared worker procedure at `claude/agents/plan-worker-deep.md:96` (and the same text in the lite body) says a reproducer row starts "only while no other row is in flight ... so the build is yours alone while you run, and you make the call twice". The confirm-it-fails-first step relies on that isolation. Task 41 owns both worker bodies but does not say whether this paragraph is rewritten, whether a reproducer row keeps exclusivity while plain `builds` rows share the cap, or whether the two-call confirm still holds with a second build task running beside it. The worker would have to decide that.

2. **Task 44: what `--add-milestone` takes, and the carrier.** The Action names "/plan-v2 <slug> --add-milestone" but never says what follows the flag (a goal text, an id, or nothing, with the orchestrator asking). `claude/commands/plan-v2.md:3` and its flag table (line 24) have no such flag, and no milestone C task adds it. Task 49 owns `plan-v2.md` but only its `--require` list. The worker would have to invent the argument rule in the engine SKILL.md's Arguments section, and users would not see the flag in the carrier.

3. **Task 48: the requests.md gate and the reference index are outside its files.** The Action says to "Gate the read of requests.md on plan request list showing a request for the run". The unconditional instruction to read requests.md sits in the step table at `claude/skills/implement-v2-engine/SKILL.md:58`, and the reference index at lines 74 and 78 describes the drain.md and finish.md sections this task moves out. That file is not in task 48's files. Task 48 lists `claude/skills/plan-v2-engine/SKILL.md`, which is justified only by its `plan-flow.md section 13` pointer at line 111. Task 40, which runs earlier and owns implement-v2-engine/SKILL.md, is not told to make the change. The worker can gate the read only inside drain.md section 5a and must leave the step table telling the orchestrator to read requests.md anyway.

## False premises

1. **Task 42, Detail:** "harness.test.mjs asserts the 300-character cut in two places". It asserts it in five tests: `claude/workflows/tests/harness.test.mjs:164-169` (review-v2), `:342` (plan-v2-review), `:363` (plan-v2-investigate), `:378` (plan-v2-prove) and `:720-728` (implement-v2-milestone). A worker who moves two of them leaves three failing. Task 42's only accept check is a grep, so this would first show up in task 41's `node --test` guard at the gate.

2. **Task 47, Action:** "Use review run start --flow-bounds for a flow-bound run in place of the hand rule". This assumes the hand rule is in survey.md, agent-waves.md or compose.md. It is in `claude/skills/review-v2-engine/SKILL.md:98-104` (Stage 1, "A flow-bound run whose task rows carry commit stamps" and "Follow-up commits"), which is outside task 47's files (task 43 owns it). The accept check `grep -rq 'flow-bounds' claude/skills/review-v2-engine` passes on any mention in survey.md, so the hand rule could survive unchanged with a passing check.

3. **Task 49, Action:** "Add the capability names ... to [each carrier's] pre-flight --require list", with `claude/commands/review-v2.md` among the files. review-v2.md has no `capabilities --require` line (rg count 0). The review engine's list is at `claude/skills/review-v2-engine/SKILL.md:75`, outside task 49's files, so `review_flow_bounds` (B's capability, `.claude/flows/v2-soak-fixes/tasks.toml:2515`) has no place to go within this task.

## Minor observations (not counted)

- No task updates the agents' own "Keep it to 300 characters; the Workflow cuts a longer one": `claude/agents/ui-inspector.md:69`, `plan-worker-lite.md:176`, `plan-worker-deep.md:176` and `plan-review-lead.md:42`. After task 42 their reason for the limit no longer holds. Task 41 owns the two worker bodies but is not told to change this.
- Task 40 lists `implement-v2-engine/SKILL.md` but never says what changes there. The likely sites are the step table and the "tell the user progress.json and plan progress exist" line.
- Task 45: `tomlctl flow list` includes v1 flows, where `plan stage` has no plan.toml. The task does not say to treat that failure as "no open run", though the constraint "A slug with no open run stays checked" points that way.
- Task 48: `review-plan-v2.md:38,107` and `plan-v2-engine/references/approve.md:36,44,55,61` point at plan-flow.md sections 10-12. Those pointers keep working only if the moved sections leave numbered stubs, which the "linked from where it was" constraint implies but does not state.
- Every task cites `design/direction.md#milestone-c`. Tasks 37, 38, 39, 40, 41 and 43 also cite gate-rules, progress or tracking sections that settle their shapes.

## Check commands (run on the present tree, before any change)

All forward checks fail now (exit 1), as they should before the change:

- 36a `! grep -qi 'give options a .preview' claude/skills/v2-dialogue/SKILL.md`: exit 1 (rule 3 matches at line 22)
- 36b `grep -qi 'preview' ... && grep -qi 'reject' ...`: exit 1. This check is weak: any mention of both words passes it.
- 37 `grep -q -- '--resume' ... && grep -q 'progress.json' ... && grep -qi 'stop to fix' .../gate.md`: exit 1
- 38 `! grep -q 'where-prefix "reason=gate' ... && grep -qi 're-scope at the gate' .../gate-fix.md`: exit 1 (gate-fix.md:121 holds the old count)
- 39 `grep -q 'get stage' finish.md && grep -q 'transcript-dir' run-milestone.md && ! grep -q 'transcripts-\*' report.md`: exit 1
- 40 `grep -q 'plan drain' drain.md && grep -q 'plan drain' reentry.md`: exit 1
- 41 `node --test claude/workflows/tests/harness.test.mjs` (guard, run by gate): 37 pass, 0 fail, about 0.2 s. Existing tests at lines 638 and 663 assert the exclusive slot and must be rewritten by task 41.
- 41b `! grep -q 'builds(t) ? inFlight.size === 0' claude/workflows/implement-v2-milestone.js`: exit 1 (line 317 matches)
- 42 `! grep -q 'ESCALATION_CHARS = 300' claude/workflows/*.js`: exit 1 (six scripts define it)
- 43 `grep -q 'flow tracking' open-and-challenge.md && ... approve.md && grep -q 'dev-tools' backlog-capture/SKILL.md`: exit 1
- 44 `grep -qi 'follow-up milestone' elaborate.md && grep -q -- '--before' elaborate.md`: exit 1
- 45 `grep -q 'open_runs' fanout-check.sh`: exit 1
- 46 `grep -q 'runners' ... && grep -q 'rerun_max_s' write-and-prove.md`: exit 1
- 47 `grep -rq 'flow-bounds' claude/skills/review-v2-engine && grep -rq 'escalation record .*--index' claude/skills/review-v2-engine`: exit 1. It can pass without the hand rule being replaced (false premise 2).
- 48 `test -f finish-reentry.md && test -f drain-leftovers.md && test $(wc -c < drain.md) -lt 27000`: exit 1. drain.md is 29631 bytes today, and task 40 adds to it first.
- 49 `grep -q 'plan_drain' implement-v2.md && grep -q 'flow_tracking' plan-v2.md`: exit 1

Premises confirmed: `plan milestone update` with `--gate` replacing the list exists. `plan decide --new` refuses a row carrying an id. `rejected` is `{option, because}` (plan-store.md:241). `tasks add` is refused on an audited store, so `add-many` with `reason` is needed (tasks-write.md:119,161). `plan stage` prints `open_runs`. `plan request list` exists. `flowStoresTracked` is read at open-and-challenge.md:28-43, approve.md:153, finish.md:64,109 and report.md:71. The transcripts side file is at run-milestone.md:271. drain.md names `result.json` under `<runs>/checks/task-<n>/` at lines 104 and 133. The B verbs and keys C names (`--resume`, `plan drain`, `flow tracking`, `--get stage`, `--transcript-dir`, `--flow-bounds`, `escalation record --index`, gates keys `runners`, `needs`, `retry`, `transient`, `rerun_max_s`, `expected_s`, and `task-result.json`) are all defined by milestone B tasks in the flow's tasks.toml. They are not installed yet, which is expected, since every task in the flow is still pending.

## Coverage

Read the worker view and files list for tasks 36-49. Checked the named files: v2-dialogue SKILL.md, ui-layout.md, triage-and-close.md, compose.md, review-plan-v2.md, visual.md, apply-rows.md, apply-v2-engine SKILL.md, gate.md, gate-fix.md, finish.md, report.md, run-milestone.md, drain.md, reentry.md, implement-v2-engine SKILL.md, implement-v2-milestone.js, harness.test.mjs, plan-worker-lite/deep.md, shared-blocks.toml, the six Workflow scripts, open-and-challenge.md, approve.md, review-v2-engine SKILL.md, backlog-capture SKILL.md, elaborate.md, plan-v2-engine SKILL.md, fanout-check.sh, cold-read.md, write-and-prove.md, survey.md, agent-waves.md, plan-flow.md, the four carriers and CLAUDE.md. Checks were made by rg and the CLI's `--help`. I could not run B's new verbs, which are not built, so their shapes are taken from the design sections in the worker views and from B's task rows. I read no other note under notes/.
