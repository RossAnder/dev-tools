Verdict: Neither. The reproduce Workflow can only re-judge finding ids already in a review store (claude/workflows/review-pipeline.js:38), and a `review-finder` cell needs a whole composed review run with a surveyor-written pack (tomlctl/src/review/query.rs:450). The least machinery is one one-shot Agent dispatch after the drain's reproduce and settle checks and before the gate, whose duplicates the engine mints as fix rows in the gate-fix row shape (claude/skills/implement-engine/references/gate-fix.md:72), gated by the ordinary full gate.

```toml sources
read_at = "76465e0182cb1294b5fc4b540be6ea4a6997d39a"
dirty = ["docs/flows/accretion-guards/brief.md"]

[[source]]
path = "claude/skills/implement-engine/references/drain.md"
line = 189
claim = "When every row is done the drain goes to the gate by way of the reproduce check (rows that fix findings) and the settle drain (rows that settle findings)"

[[source]]
path = "claude/skills/implement-engine/references/drain.md"
line = 85
claim = "The lane check is a tomlctl verb, plan emit lane-check, run inside drain step 3; it dispatches no agent"

[[source]]
path = "claude/skills/implement-engine/SKILL.md"
line = 29
claim = "Three Workflow launches: implement-milestone (workers), review-pipeline in mode reproduce (reproduce:<id>), and implement-visual (visual:<id>); each uses args first, no fallback and no resume"

[[source]]
path = "claude/skills/implement-engine/SKILL.md"
line = 30
claim = "Every Agent dispatch is one-shot; the visual capture already dispatches the verification agent through the Agent tool, so a non-worker Agent dispatch has precedent"

[[source]]
path = "claude/skills/implement-engine/SKILL.md"
line = 63
claim = "The visual pass runs after the gate passes and before the commit, not between the drain and the gate"

[[source]]
path = "claude/skills/implement-engine/SKILL.md"
line = 102
claim = "The reproduce check is the one vet pass over a worker's return and judges one finding at a time; there is no cross-task comparison"

[[source]]
path = "claude/skills/implement-engine/references/apply-rows.md"
line = 61
claim = "The reproduce check runs only when a row's link carries fixes; its units come from plan emit reproduce-units, and checkers and verifiers record gone, reproduces or unsettled"

[[source]]
path = "claude/skills/implement-engine/references/apply-rows.md"
line = 148
claim = "Reproduce fix rows carry their own reason prefix and a two-round cap separate from the gate's"

[[source]]
path = "claude/workflows/review-pipeline.js"
line = 38
claim = "Reproduce mode runs no cells, and it refuses units whose findings list is empty or not F<n> ids, so it can judge findings that already exist but cannot find new ones"

[[source]]
path = "claude/workflows/review-pipeline.js"
line = 156
claim = "Reproduce mode dispatches review-verifier, and review-checker for checker-routed units"

[[source]]
path = "claude/workflows/review-pipeline.js"
line = 233
claim = "Cell mode refuses a launch without run, wave, depth, pack_path, cells and both return schemas"

[[source]]
path = "tomlctl/src/review/query.rs"
line = 450
claim = "A review-finder cell's assignment always names <run-dir>/pack.md; only review-finder-cf goes without a pack"

[[source]]
path = "claude/skills/review-engine/SKILL.md"
line = 122
claim = "pack.md is written by the stage-2 survey: a review-surveyor dispatch plus a verification baseline dispatch, before compose and wave"

[[source]]
path = "claude/skills/tomlctl/references/review-runs.md"
line = 16
claim = "Review run bounds are commits, and changed_lines and the diff detectors read base..head, so a milestone's uncommitted edits are invisible to them"

[[source]]
path = "claude/skills/tomlctl/references/review-apply.md"
line = 26
claim = "review schedule --milestone mints apply rows whose gate-owned accept check is review reproduce-status --expect gone, so a review-store finding reaches the gate only by way of apply rows and the reproduce check"

[[source]]
path = "claude/skills/implement-engine/references/gate-fix.md"
line = 72
claim = "Gate-fix rows are minted from gate command failures, with files the failure points at whichever task wrote them; this is the row shape a cross-sibling duplicate needs"

[[source]]
path = "claude/skills/implement-engine/references/gate-fix.md"
line = 136
claim = "Gate rounds are counted from gate_round records, and a gate <id> round <n> prefix names a narrow list's rows, so pre-gate rows must not borrow that prefix"

[[source]]
path = "tomlctl/src/plan/next.rs"
line = 229
claim = "plan next derives the reproduce step from review-store state and the reproduce/gate reason prefixes; a new pre-gate step needs its own branch here to survive re-entry"

[[source]]
path = "tomlctl/src/plan/records.rs"
line = 783
claim = "plan run start takes a free-form --step; only --store-digest is tied to implement:<id>, so a reconcile:<id> run can be recorded with no verb change"

[[source]]
path = "claude/skills/review-lenses/lenses/duplication.md"
line = 14
claim = "The duplication lens's question and probes already state what reconcile should look for, including the rule of three and what it does not flag"

[[source]]
path = "docs/flows/accretion-guards/brief.md"
line = 93
claim = "S9: before a milestone of more than one task is gated, its tasks' work is compared once, and what is found is fixed in that milestone or put to the user"
```

## Answer

**What runs between the drain and the gate today.** The order is drain → reproduce check → settle drain → gate → visual pass → commit.
- **Lane check:** a tomlctl verb, `plan emit lane-check`, in drain step 3. It dispatches no agent.
- **Reproduce check:** only when a row `fixes` a finding. It launches the `review-pipeline` Workflow in `mode: "reproduce"` as a `reproduce:<id>` run, which dispatches `review-checker` and `review-verifier`.
- **Settle drain:** only when a row `settles` a finding.
- **Visual pass:** runs after the gate, not before it. It uses one `verification` Agent dispatch for the capture, then the `implement-visual` Workflow with `ui-inspector` agents.

Nothing compares sibling tasks' work.

**The reproduce Workflow does not fit.** It judges finding ids that already exist and finds nothing new. Adding a "find" mode would make a new mode in a 411-line script.

**A review-store run with `review-finder` is the heaviest option.** A finder cell always reads `pack.md`, which only the survey writes. So each milestone would need:
- `run start`;
- the survey, with a surveyor and a baseline `verification` dispatch;
- compose;
- the cell wave and its verifiers;
- triage;
- `review schedule`, which mints apply rows;
- a reproduce check over them.

Its diff bounds are commits, so the milestone's uncommitted and untracked work is invisible to `changed_lines` and the diff detectors. Its one advantage: the scheduled rows' accept check (`reproduce-status --expect gone`) feeds the gate with no new fix-round logic.

**Least machinery:**
1. After the reproduce and settle checks, when the milestone has more than one task, make one one-shot Agent dispatch. Visual capture's `verification` dispatch is the precedent.
2. Give it the milestone rows' `files`, read from the task store, and the duplication lens's question. It writes one note.
3. The engine mints one fix row per duplicate, in the gate-fix row shape: `files` span the copies, and `reason` opens `reconcile <id>: `, never `gate <id> round` (that prefix is how the gate's narrow list and `plan next` find its rows).
4. The pass runs once, with no rounds of its own. The ordinary full gate then covers its rows, and any regression enters the existing gate-fix round.
5. A duplicate the engine will not fix goes to the user, which meets S9.

**New parts this needs:**
- recording a `reconcile:<id>` run, which `plan run start` already accepts (free-form step);
- a `plan next` branch so re-entry skips a finished reconcile;
- one engine reference section;
- the choice of agent and how it returns its findings (an open design decision).

## Findings

- **Library/API or file**: claude/workflows/review-pipeline.js:38 (reproduce mode), :66-68 (unit validation)
- **Source**: file read at HEAD 76465e0
- **Evidence-grade**: high
- **Finding**: The reproduce Workflow cannot host the reconcile step: it judges only finding ids that already exist (`F<n>`, non-empty per unit) and has no finder stage.
- **Details**: A unit with an empty `findings` is refused with "no agent launched". The mode dispatches only `review-verifier` (line 156) and `review-checker` (line 186), and writes `[[reproductions]]`, a verdict on a fix, not a new finding. Reusing it would mean a new mode, a schema and new prompts, more than a single dispatch.
- **Counter**: A reproduce unit that accepts a free question with no finding ids would refute this; the validation at :66 shows none exists.
- **Impact on plan / report**: Rule out the reproduce Workflow as the host.

- **Library/API or file**: tomlctl/src/review/query.rs:450-452 (finder projection, `pack`); claude/skills/review-engine/SKILL.md:122 (stage 2 survey)
- **Source**: file reads at HEAD
- **Evidence-grade**: high
- **Finding**: A `review-finder` cell cannot run without a full survey, because its assignment always names `<run-dir>/pack.md`, which only the review-surveyor writes.
- **Details**: Only `review-finder-cf` skips the pack, and `review plan` admits it only for `["correctness"]`, not `duplication`. In cell mode, `review-pipeline.js:233` refuses a launch without `pack_path`, `run`, `wave` and `schemas`. One finder per milestone therefore costs run start, a surveyor, a baseline `verification` dispatch, compose, the cell wave with verifiers, triage, then `review schedule` and a reproduce check.
- **Counter**: A finder that runs a cell happily with `pack.md` absent would refute this. The finder agent reads the pack for its CONSTRAINTS and BACKLOG fences (claude/agents/review-finder.md:31); I did not test a finder against a missing pack.
- **Impact on plan / report**: The review-store route is too heavy for a per-milestone step under S10's weight budget.

- **Library/API or file**: claude/skills/tomlctl/references/review-runs.md:16
- **Source**: file read at HEAD
- **Evidence-grade**: high
- **Finding**: Before the gate a milestone's work is uncommitted, so a review run measures none of it.
- **Details**: `changed_lines` and the diff detectors read `base..head`, so uncommitted edits are invisible to them. With `base = HEAD` the run falls back to the scope's tracked line count, which leaves out the milestone's new, untracked files. `--flow-bounds` needs commit stamps, which the milestone gets only after its commit.
- **Counter**: A review run started over the working tree including untracked files would refute this; review-runs.md:16 states that uncommitted edits are invisible.
- **Impact on plan / report**: A second reason against the review store. Whatever reconcile uses, its scope must be the milestone rows' `files` read from the task store, not a git diff.

- **Library/API or file**: claude/skills/implement-engine/references/gate-fix.md:72-80, :136; tomlctl/src/plan/next.rs:229-255
- **Source**: file reads at HEAD
- **Evidence-grade**: high
- **Finding**: Reconcile's fix rows should use the gate-fix row shape but their own `reconcile <id>: ` reason prefix, and run once with no round counter; the ordinary full gate then covers them.
- **Details**: The gate-fix shape fits a duplicate that spans siblings: `files` are taken from wherever the failure points, whichever task wrote them, and `executor` is lite or deep. But `gate <id> round <n>` names the rows the narrow gate list reruns, and rounds are counted from `gate_round` records (:136), so pre-gate rows that borrowed that prefix would corrupt the narrow list. `next.rs` derives the reproduce step from the review stores and from the reproduce and gate prefixes, so a reconcile step needs its own branch there to survive re-entry. `plan run start` accepts a free-form `--step` (records.rs:783), so `reconcile:<id>` can be recorded without a verb change. Files touched: implement-engine `SKILL.md` (step table) and a new or existing reference section, `references/drain.md:189` (the hop), and `tomlctl/src/plan/next.rs` with its doc row in `claude/skills/tomlctl/references/plan-next.md`. This needs a plan.
- **Counter**: The finding fails if a once-only pass must instead get its own capped fix rounds, as the reproduce check and the visual pass each do (apply-rows.md:148, visual.md:222). In that case it becomes a fourth round family, not this lighter shape.
- **Impact on plan / report**: Use this shape for the reconcile milestone's tasks. Still open for the plan: which agent to dispatch (an existing research agent given the duplication lens's question, or a new one) and how it returns duplicates (a note under `docs/flows/<slug>/notes/run/` or a structured return).

Coverage: read in full the implement-engine sections apply-rows.md §Reproduce check (61-185), gate-fix.md 1-160, review-pipeline.js 20-130 and 225-411, review.md 160-230 and the lens duplication.md. Read in part implement-engine SKILL.md, drain.md, gate.md, visual.md, checkpoint.md, review-runs.md, review-apply.md, review-engine SKILL.md 90-170, review/query.rs 425-470, plan/next.rs 215-265 and plan/records.rs 783-827. Ruled out: the visual pass as a host (it runs after the gate, SKILL.md:63); the checkpoint's review as the mechanism (it runs after the commit and only on the user's yes, checkpoint.md:54-64); and `review-finder-cf` (correctness only, and diff-based, so blind to untracked files). Not run: no agent was dispatched against a missing pack, and no build.
