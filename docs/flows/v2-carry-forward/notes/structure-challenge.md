Verdict: restructure, narrowly: give "the work left in the flow" one page and one agreed-direction record, which elaboration and the checkpoint both use; every other seam holds and is extended in place

```toml sources
read_at = "396e04bf75f017702c2bc12bc04cfa5622af8fca"
dirty = []

[[source]]
path = "claude/skills/implement-engine/references/checkpoint.md"
line = 96
claim = "Step 4 already reconsiders the remaining milestones, one closed question each, at most four to a round"

[[source]]
path = "claude/skills/implement-engine/references/checkpoint.md"
line = 105
claim = "A keep is recorded nowhere, so a resumed pass asks again"

[[source]]
path = "claude/skills/implement-engine/references/checkpoint.md"
line = 64
claim = "The checkpoint's review is /review with --flow and no scope, and no lens is forced"

[[source]]
path = "claude/skills/plan-engine/references/elaborate.md"
line = 129
claim = "Elaboration reads what one milestone stands on; line 137 reads the built code, and no line reads the attempts"

[[source]]
path = "claude/skills/plan-engine/references/elaborate.md"
line = 234
claim = "Elaboration's only backlog step promotes items its rows already close; it runs no lookup"

[[source]]
path = "claude/skills/plan-engine/references/elaborate.md"
line = 369
claim = "Elaboration's commit stages notes and design files with no secret scan"

[[source]]
path = "claude/skills/plan-engine/references/approve.md"
line = 105
claim = "First approval asks keep or move for each deferred milestone, and line 107 records nothing on a keep"

[[source]]
path = "claude/skills/plan-engine/references/approve.md"
line = 80
claim = "The secret scan is written here, for the first approval's commit"

[[source]]
path = "tomlctl/src/plan/checkpoint.rs"
line = 458
claim = "raised() already gathers backlog items, unanswered decisions and pending questions, since the last finished checkpoint"

[[source]]
path = "tomlctl/src/plan/checkpoint.rs"
line = 118
claim = "plan checkpoint already prints every remaining milestone with its goal and state"

[[source]]
path = "tomlctl/src/plan/stage.rs"
line = 109
claim = "Only elaborate, cold-read, checkpoint and survey steps may stay open after approval without blocking plan stage"

[[source]]
path = "claude/skills/plan-engine/references/open-and-challenge.md"
line = 305
claim = "The surface step is recorded by a start and a finish made together after the answers"

[[source]]
path = "tomlctl/src/plan/view/usable.rs"
line = 108
claim = "The worker view lists only finished rows beside a task"

[[source]]
path = "claude/workflows/implement-milestone.js"
line = 403
claim = "The siblings a worker is told of are flattened to file paths"

[[source]]
path = "claude/agents/plan-worker-deep.md"
line = 34
claim = "A worker reads its view in step 2 and marks its row in-progress only in step 6"

[[source]]
path = "tomlctl/src/plan/holders.rs"
line = 153
claim = "holder() already works out which rows could run beside a task; its closure() is private"

[[source]]
path = "tomlctl/src/plan/schema_request.rs"
line = 110
claim = "A requested change holds its correction as prose in `what`"

[[source]]
path = "tomlctl/src/plan/task_check.rs"
line = 287
claim = "The task check merges granted paths into the row, and line 522 reads accept checks from the stored spec"

[[source]]
path = "tomlctl/src/concern_owners.rs"
line = 34
claim = "The owner row's keys are a closed list, and line 509 refuses any other"

[[source]]
path = "tomlctl/src/concern_owners.rs"
line = 92
claim = "touched() and near() compare the owner value as a path"

[[source]]
path = "claude/skills/tomlctl/references/owners.md"
line = 33
claim = "owners add clears an entry's paths when the row omits them"

[[source]]
path = "claude/skills/implement-engine/references/replan.md"
line = 130
claim = "What every minted row must carry leaves out precedent, as the example at line 97 does"

[[source]]
path = "tomlctl/src/plan/check.rs"
line = 907
claim = "The missing-precedent warning covers only rows being authored, so no row minted during a run"

[[source]]
path = "claude/skills/implement-engine/references/drain.md"
line = 70
claim = "Worker-reported side findings wait for step 8, after the gate"

[[source]]
path = "claude/skills/implement-engine/references/finish-reentry.md"
line = 53
claim = "Raised work never goes into this milestone, whose gate has already run"

[[source]]
path = "claude/skills/implement-engine/references/cleanup.md"
line = 12
claim = "The cleanup queue is this flow's open items that are ready and tagged cleanup"

[[source]]
path = "claude/skills/review-engine/references/plan-flow-after.md"
line = 7
claim = "A plan review gets one re-check in total; line 36 copies the first run's pack; line 61 forbids assembling targets by hand"

[[source]]
path = "tomlctl/src/plan/target.rs"
line = 489
claim = "The review delta spans every record and is empty when no review ever finished"

[[source]]
path = "tomlctl/src/plan/run_report.rs"
line = 58
claim = "The recorded report is built from entries and holds no figures"
```

## The restructure

### Why the present structure does not hold here

**Claim 1. Leaving the remaining work where it is will force two pages to ask the same thing in two contradictory ways.** The user must read one account of every milestone left, as one piece, and answer in their own words before any is detailed. Two pages would each need that account:

- `checkpoint.md:94-125` already asks about the remaining milestones, but one closed question each, up to four a round (`:96`), with fixed answers (`:98-103`).
- `elaborate.md` takes one `<id>` (`:3`) and reads only what that milestone stands on (`:129-145`). It can start with no checkpoint, so it needs the stop itself.

Added to elaboration alone, a checkpoint asks four pickers and the elaboration after it asks the account, about the same milestones. Added to the checkpoint alone, elaborating without one skips it. Added to both, the answers table, the fact list and the "has anything changed" test are written twice, in two engines.
*Refuted if* elaboration can only be reached through a checkpoint, or the user wants step 4's per-milestone questions kept beside the account.

**Claim 2. "No stop when nothing has changed" has nothing to compare with.** A keep is recorded nowhere, and the page says a resumed pass therefore asks again (`checkpoint.md:105`). First approval's keep also changes nothing (`approve.md:107`). `plan checkpoint` counts what was raised only since the last *finished checkpoint* (`checkpoint.rs:464-470`), so a direction agreed at an elaboration would not reset it.
*Refuted if* a stored record already dates the user's last word on the remaining milestones. I found none.

### The draft

**One new page**, `claude/skills/plan-engine/references/rest-of-flow.md`, owned by the plan engine because it changes the plan. It holds:

1. **Is a stop due.** Read `plan checkpoint`; none is due when nothing has landed, been raised or been re-planned since the direction was agreed.
2. **The facts.** What remains, what finished milestones built, changed, departed from and left undone, what the user answered during runs, the open backlog items on that ground, and the owner entries near it.
3. **The account and the one open question.** Every milestone left, as one piece, with what the planner would merge, make general, reshape or drop, and each new page, service or table named beside what it would sit next to. The backlog items go in the same account, so their triage adds no second stop.
4. **Carrying out the answer.** The keep, reshape, drop and backlog procedures of `checkpoint.md:98-125`, plus merge and generalise, which exist nowhere today. Reshape and add still link to `elaborate.md`'s own sections.
5. **Recording it.** A decision for what was agreed, and a `direction` run row for when.

**What moves or shrinks**

| Page | Change |
|---|---|
| `checkpoint.md` step 4 | Becomes a pointer to the page. Its table and four procedures leave |
| `elaborate.md` | Runs the page before section 1's `plan run start`. Section 1 keeps the reading of its own milestone |
| `approve.md:105-119` | Stays, since nothing is built yet. Its answers write the first `direction` row, so an elaboration straight after approval makes no stop |
| `plan checkpoint` (`checkpoint.rs`) | Gains when the direction was agreed and what changed since. It already loads the plan, tasks, backlog and inputs stores (`:51-120`), so no new verb is needed |

**Detailing several milestones.** The page is read once for the flow; sections 1 to 7 of `elaborate.md` then run per milestone. Nothing in those sections needs to become multi-milestone, and the per-milestone run rows, cold read and flip stay as they are.

**A trap.** After approval, an open run row whose step is not on the short list in `stage.rs:109-118` blocks `plan stage`. Record `direction` by a start and finish made together once the user has answered, as `surface` is (`open-and-challenge.md:305-306`), and `stage.rs` needs no change.

**Size.** The page should come out near neutral: about 4 KB leaves `checkpoint.md`. If it grows past what leaves, the restructure has failed its own test.

## Where the present structure holds

Each of these lands in one existing home. The forced edit is what the planner might miss.

**Workers knowing what runs beside them.** The home is `plan/view/usable.rs`. Dropping its `Done` filter (`:108`) is not enough: a worker reads its view in step 2 and marks its row in-progress in step 6 (`plan-worker-deep.md:34` and after), so workers started together would not see each other. This forces the list to come from the task graph, not from status. `holders.rs:153-207` already has that rule, with a private `closure()` (`:210`) to share. The Workflow script needs no change.
*Refuted if* rows are marked in-progress before the worker's first read.

**A granted check correction reaching the worker's own check.** The task check already overlays granted paths (`task_check.rs:287`), so that is the seam. But a granted change is prose (`schema_request.rs:110-117`), which no code can apply. This forces the request to carry the accept entry's position and its new command. The overlay must go on the loaded task store before `gate_sets_with` (`:291`), not on the row: worker-owned checks and gate-derived proofs both read the stored spec (`:291`, `:522`).
*Refuted if* `what` is already required to be the literal command.

**Owners naming a function or section.** A separate optional key, not a longer `owner` value: `touched` and `near` compare `owner` as a path (`concern_owners.rs:92-137`), and `review schedule` writes it straight into a `precedent` path. Two consequences:

- An installed `tomlctl` without the key refuses the whole record (`:34`, `:509`), so the binary must be installed before the first row carries it.
- Filling in existing entries through `owners add` wipes their `paths` unless each is restated (`owners.md:33-35`). The record holds 266 entries.

**Every row naming what it builds on.** The gate-fix, duplicate, visual, cleanup and drain rows already take their shape from `replan.md`, "New tasks", so one edit there reaches them. Its example and its list of what a row must carry both omit `precedent` (`:97-122`, `:130`). `plan check` skips rows minted after approval on purpose (`check.rs:883-885`), so enforcement belongs where the row is added, and `review schedule` needs an entry for a finding with no owner.

**Small debts fixed in their own milestone.** This is a new input in `replan.md`'s table, minted before the duplicate check so that check covers it. Two lines say the opposite and must change with it: `drain.md:70` (every other entry waits for step 8) and `finish-reentry.md:53` (never into this milestone).

**Architecture at every checkpoint.** `--lens +architecture` on the one `/review` call at `checkpoint.md:64`. The flag exists.

**A picked batch as one milestone.** `cleanup.md` sections 2 and 3 already do it. Only section 1's queue stands in the way, since it admits this flow's tagged items alone (`:12`). Let a list of picked ids enter at section 2.

**The secret scan.** Point `elaborate.md` section 6 at `approve.md` section 2 rather than copy its pattern.

**The change's size in the report.** The record holds entries and no figures (`run_report.rs:58-155`). Compute the size from the milestone's commit stamps in its own module, not inside that 1,154-line file.

**The interview and the owner record for investigators.** Text edits to `open-and-challenge.md` section 1, `write-and-prove.md` section 1 and two agent files. A verbatim request in the brief adds a section to `BRIEF_SECTIONS` (`open.rs:205`), which plan review digests, so existing briefs without it need tolerating.

## The one part that does not fit cleanly

**The small plan review of a risky later milestone.** The re-check mode of `plan-review` is the right size, but three rules block it as written:

- one re-check in total per plan (`plan-flow-after.md:7`);
- it copies the first run's pack (`:36`), so a flow whose review was skipped has nothing to start from, and its delta is empty by definition (`target.rs:489-492`);
- its targets are the whole flow's delta, never assembled by hand (`:61`), which would pull in replans of finished milestones.

This forces a third entry beside "from approval", with targets filtered to the milestone by `tomlctl`, and a stated answer for the flow that was never reviewed. Settle that before writing tasks. If the answer is a second Workflow, the cost likely outweighs the benefit; one extra question set in the milestone's existing cold read is the cheaper fallback.

## Coverage

**Read in full:** both engines' `SKILL.md`; `elaborate.md`, `open-and-challenge.md`, `write-and-prove.md`; `checkpoint.md`, `cleanup.md`, `duplicate-check.md`, `finish.md`, `finish-reentry.md`, `replan.md`, `requests.md`, `shared-code.md`; `in-a-flow.md`; the `dialogue` skill; `plan-investigator.md` and `plan-challenger.md`.
**Read in part:** `approve.md`, `report.md`, `drain.md`, `drain-leftovers.md`, `gate-fix.md`, `run-milestone.md`, `area-cleanup.md`, `cold-read.md`, `plan-flow.md`, `plan-flow-after.md`, `plan-worker-deep.md`, `plan-cold-reader.md`, `implement-milestone.js`, `plan-review.js`, and in `tomlctl/src` `concern_owners.rs`, `plan/{checkpoint,view,view/usable,task_check,request,schema_request,holders,lane,stage,check,target,records,run_report,run_note,drift}.rs`, `tasks/{precedent,schema,update,milestones}.rs`, `review/{runs,schedule}.rs`.
**Not run:** no build, test or Workflow. The size estimate is from line ranges, not a draft.

**Ruled out**

- *Splitting `elaborate.md` by moving "A milestone sent back" and "Follow-up milestone" out.* Tidier, but no criterion forces it.
- *A new verb or stored digest for what milestones built.* The attempts already hold it, and `report.md` already reads them with one `items list` call.
- *A new agent to write the account.* The planner holds the intent, and it would add an agent to every elaboration.
- *Folding elaboration into the checkpoint.* Elaboration may run in a second session beside a live run (`elaborate.md:3`); a checkpoint cannot.
- *A scheduling command for small batches.* The cleanup round's milestone already covers it.
- *One shared module for minting rows.* `replan.md`, "New tasks", is already that home.
