# v2-carry-forward

> Draft opened 2026-12-06 to hold this plan's context, brought up to date and interviewed on 2026-12-28.
> Plan 3 of three; see Background. What the interview added stands beside S1 to S9, which are as they were
> before it. Nothing is dropped unless the user says so, point by point.

## Intent

- The user, 2026-12-06, on the private project's run: "fold recorded backlog items into later plan elaborations
  for triage and fixing", and "better overarching consideration for clean and DRY architecture over many
  distinct implementations". Then: plan "optimal fixes and improvements or overhauls".
- Copies and shared code moved to the flow `reuse-before-copy` on 2026-12-27, by the user's pick. It
  closed on 2026-12-28.
- The user, 2026-12-28, on what that flow left open in sharing knowledge between tasks, at planning and
  while they run: "could we make it part of the v2-carry-forward flow along with any other related
  work".
- So this plan is about what a flow learns reaching the work that comes after it: from finished
  milestones to the planning of later ones, between tasks, and from the backlog to both.
- The user, 2026-12-28, in the interview: "The main work is the inter-task knowledge sharing at planning
  and implement stages."
- Also added there, of a flow running in a private project: "I would want the elaborated milestones to be
  planned not only one at a time and I want to be able give more input into the direction of the
  elaborations." It "seems to have me adding new overly use-case specific features that I would rather
  cover with more generic system functionality and it is just adding UI screens that extend and duplicate
  the app pages excessively without much consideration for what is there already." "I would also want the
  post milestone duplicates checks to have almost no findings with the issue being avoided. Failed if it
  just adds bloat to the flow, and distracts from quality development."

## Non-goals

Confirmed by the user on 2026-12-28:

- Gate command lists, worker test and format checks, the base tree, the worker view's size: plan 1,
  `v2-verify-early`. What the view says about other tasks and owners is this plan's, by S4.
- The visual pass, builder captures, judges and layouts: `ui-design-path`, which replaced plan 2,
  `v2-visual-loop`, on 2026-12-23.
- The rules on copies, the duplicate check and the larger cleanup of a folder, which `reuse-before-copy`
  built. S3 and S9 may change what the cleanup round before a close takes in, S6 what becomes of
  the places a shared version replaces, and S13 that a worker reads its finished change once for repeats and what the check counts
  as a milestone's own copies, S4 what a worker does about a helper an unfinished neighbour is to build, and
  nothing else of that flow's.
- A review of a whole subsystem (B-8c7d8ba0): a new review mode, which needs a trial of its own first.

## Scope budget

This plan touches the most engine text of the three. Milestones E
and F of `ui-design-path` edit some of the same pages, so run one of the two plans at a time.

Suggested order: S2 first, since the records it needs exist and only have to be read, then S4 to S7, then
the rest.

The user's pick on 2026-12-28: small growth, then review. What an agent reads, and the agents and stops
of a milestone, are measured before the first change and after the last.

## Success criteria

S1 to S9 are the points the brief held before the interview, in their own words. "Today" is how the engine
stood on 2026-12-28.

- S1: When a milestone is planned in detail after approval, the open backlog items that bear on it are put
  to the user, and one picked for fixing becomes a task that resolves it when the milestone commits.
  Today: Open and the checkpoint between milestones both do this, and an elaboration promotes the
  items its tasks close. It never looks up which items are open.
- S2: A milestone planned in detail later is written from what earlier ones built and recorded: what each
  worker built for others, what it changed or departed from, what it left undone, and what the user
  answered during a run. It is checked as an upfront milestone is.
  Today: an elaboration reads the code, the commits and the changes made by hand, and gets a cold
  read. It is not told to read the workers' notes, and gets no plan review.
  Picked 2026-12-28: every later milestone keeps its cold read, and gets a small plan review as well when
  it changes stored data, adds a page or service, or grows well past what was planned.
  That review is the present plan review, given a way to run on one milestone (D1).
- S3: A debt other than duplication that a worker reports in its own milestone is fixed in that milestone
  or the cleanup round, within a cap, and is not left for after the flow.
  Today: the cleanup round takes items tagged `cleanup`, and little but copies gets the tag
  (B-95808fe7).
  Picked 2026-12-28: a clear fix in files the milestone already holds is made before its gate, up to a
  small cap; anything else waits for the cleanup round.
- S4: A worker knows what the tasks running beside it are building, not only which files they hold.
  Today: its view shows what finished tasks built. Of a running one it is given the file names.
  Picked 2026-12-28: at the start of its work, and with no live updates (D4).
- S5: The owner record says which function, or which section of a page, answers a concern, and not only
  which file holds it.
  Today: an entry names a file or a folder.
  The worker that finishes the task fills in the name, and it is checked when it is read.
- S6: Every task says which code it builds on, or which search found none, and a task made from a review
  finding, a gate failure or a duplicate is no exception.
  Today: planned tasks do. A task made from a finding does only when the finding names an owner.
  A task that makes a shared version names every place that has to move to it, and each is given to a
  task. Today 69 tasks of one flow were told to leave such a place alone.
- S7: The agents that investigate a plan and challenge its structure are shown the owner record.
  Today: only the planner reads it, when it writes the tasks.
- S8: Architecture is judged while the flow runs, not only in a review started by hand at the end.
  Today: a checkpoint can review the work between milestones, but the architecture lens is only a
  candidate there, on one signal.
  Picked 2026-12-28: the review a checkpoint offers always carries it.
- S9: A batch of small backlog items has a route through the engine, with its gate and its automatic
  resolution, that costs less than a plan of its own.
  Today: `/plan --from` and the cleanup round. No verb schedules backlog items as
  `review schedule` does findings.
  Picked 2026-12-28: the user picks the items and they run as one gated milestone, as the cleanup round
  does, with no scheduling command of its own.

Added in the interview, beside the nine:

- S10: Before later work in a flow is detailed, the user reads one account of every milestone left, as one
  piece: what is built, what the app already has near it, and what the planner would merge, make
  general, reshape or drop. They answer in their own words and nothing is drafted until they have. When
  nothing has changed since the direction was last agreed there is no stop.
  Today: each milestone is elaborated alone, and the user is asked about assumptions and looks.
- S11: Extending or generalising what the app has is the default, when a plan is first cut and when later
  work is detailed. Each new page, service or table is named to the user, with what it would sit beside.
  Today: nothing asks whether the work needs a new page, service or table.
- S12: An interview adds to what the user asked for and never replaces it. The request is kept word for word,
  a read-back goes through it point by point (kept, changed, added or dropped, and why), and an aside in
  an answer is a note for later unless the user says it belongs.
  Today: the interview follows the latest answer, and the read-back is a summary of the new brief.
- S13: The duplicate check after a feature milestone finds almost nothing in shipped code, because copies were
  avoided and not because it looks less hard. At most two, counting only copies the milestone itself
  wrote. A worker reads its finished change once for repeats. Today: 9 to 20 a milestone.
- S14: The flow is not heavier for any of this, and whatever has shown no benefit after three feature
  milestones is taken out again.
  Taken out to make room, by the user's pick (D3): the question per milestone whether to keep it, the
  second read-back when no point changed, the premise rerun when neither code nor rows changed, and the
  reproduce check on cleanup findings.

Backlog items taken in on 2026-12-28, by the user's picks:

- B-95808fe7, with S3: the cleanup round takes small findings other than copies.
- B-6edf6579, with S1 and S2: an elaboration scans what it commits for secrets, as an approval does, and
  brings any hit to the user before the commit.
- B-8951cf52, with S4: a worker's own check heeds a correction to its accept check granted during the run.
- B-0662159a, with S6: an accept check prefers a new case in an existing test over a new test, and a
  test-gap finding names the test to extend.
- B-f129fae4, with S14: the milestone report shows net lines, new files and the share that is tests.

The first test is the user's pick: the milestones left in the private project's flow, looked at together
in the new way.

## Background

Plan 3 of three from the post-mortem of one flow of a private project
(2026-12-05 and 12-06, run on dev-tools `923b8f4a`). The findings for all three plans are in
`docs/flows/v2-verify-early/notes/postmortem-digest.md`: sections 4 and 5 and rows W4 to W6 for this
plan. The full evidence is the raw reports `03-backlog.md`, `04-architecture.md`, `06-planning.md` and
`07-workers-review.md`, kept on the authoring machine only in the git-ignored
`.implement-runs/postmortem-2026-12/`; read them before Design. The split and its order are the
user's decision of 2026-12-06.

The evidence below is of December 2026 as the flow of the post-mortem met it. Paths that say
`implement-v2-engine` or `plan-v2-engine` are `implement-engine` and `plan-engine` now, line numbers have
moved, and "Today" under Success criteria says which gaps are left.

### Knowledge between tasks

From `reuse-before-copy`, read from its stores on 2026-12-28:

- What it delivered: a worker's view shows what the tasks it waited on built, what finished tasks beside
  it own, and the project's recorded owners. Its note says what it looked for, what it found and what it
  built for others. Over the flow, workers recorded 436 such searches: 240 called what they found, 152
  improved it, 16 followed its shape, 20 wrote something new and 8 copied. These are their own reports.
- Those notes reach later tasks through the view, but no planning step reads them.
- 62 of the 99 tasks made from review findings (milestones apply-1 to apply-4) named no code to build
  on. So did 4 of the 6 tasks first written for apply-5, by hand.
- In apply-5 a worker's view named the right owner file for "whether a task row or milestone is
  committed". The worker called a smaller function in that file and wrote the milestone's test again
  around it. The duplicate check caught it; the entry could not have named the function.
- Tasks that start together see none of each other's work. Only the duplicate check compares them.

The backlog items on the same ground that the user took in are listed under Success criteria. B-8c7d8ba0, a
review mode for a whole subsystem, stays out: see Non-goals.

B-c3b389d3 compares copying before and after `reuse-before-copy`, over three feature milestones not yet
run. S4 to S7 and S13 change what it measures, so either let those milestones run first or note there when
this plan landed.

Found on 2026-12-28 in the engine as it stands, on the same ground as S2 and S4:

- The user's answer to a worker's question is bound to that worker's task alone (`questions.md`), so no
  other task sees it.
- A departure from the plan stays in the worker's note. A later task is shown the note's path and what it
  built, not the departure.
- The view lists without choosing. For a task of `reuse-before-copy` that changed one sentence on a page,
  `plan view --for worker` prints 35 KB, of which 28 KB is other tasks' helpers and recorded owners (read
  after the flow closed, so the worker itself may have been shown less).

### What a running flow showed

Read on 2026-12-28 from the stores and sessions of the private project's flow the user described. Three
feature milestones of it were built on 2026-12-23, and five were left.

- **The shape is fixed first.** The five were cut before the first was built and have stood through three
  checkpoints. A checkpoint offers keep, reshape, drop or move, one question a milestone, and records
  nothing on a keep.
- **A special case where a general one fits.** Four clearing accounts hold money until its other half
  arrives. The next milestone adds a fifth, with a service of its own, for one kind of claim, and the one
  after adds a page for what each month still waits for. They read as one general feature.
- **A page is assumed.** The sidebar has 21 entries. `ui-directions.md` asks whether a part of a page is
  reused, extended or new, and nothing asks that of the page.
- **Copies.** The checks named 15, 16, 11, 9, 11 and 12 in the six largest rounds, before the reuse rules
  landed on 2026-12-28. The first dev-tools milestone built under all of them had 20.

### How a plan drifts from what was asked

- That flow was seeded with three backlog items and ended with 12 criteria and eight milestones. The claim
  feature came from an aside in the answer to another question: four minutes later the planner asked how
  the plan should handle such claims, a tracked feature recommended, and the pick became a criterion.
- This plan's own interview did the same on 2026-12-28: the answer to one open question replaced the nine
  points until the user stopped it.
- The causes, in `open-and-challenge.md`, section 1: the interview asks "what the discussion left open
  rather than what it already said" and again "where an answer opens a question"; the brief is filled as a
  blank skeleton, with no rule for one that has content; the read-back is a short account of the brief as
  just written. The challenge, the plan review and the test of what belongs all measure against the brief,
  so they confirm a drift already in it.
- Smaller: the planning session was compacted at least four times, and its summaries carried the intent as
  the interview drew it out, not the request.

### The backlog during a flow

- The flow minted 44 rows; no planning or run session read the open set. 13, 6 and 18 open flow rows sat
  in the files the D, E and F elaborations went on to edit. 23 of the 32 rows captured in A to E were in
  code a later milestone reopened.
- What that cost: F re-added a whole-page capture state 13 minutes after a row recorded it as breaking
  the contract; F lost a gate fix round to a matcher question captured in C; F added 1,529 lines to
  fixture copies a row had flagged in B; a wizard bug stayed open 22 hours while C and D edited its file.
- The back half already exists and is wired: a task row's `closes` and `refs`, the `promoted` status,
  `plan approve` promoting rows a task closes, and `backlog reconcile --flow <slug> --apply` at every
  milestone commit (`implement-v2-engine/references/finish.md:93-97`). It ran six times and applied
  nothing, because no row was ever linked.
- Missing: `plan-v2-engine/references/elaborate.md:39-55` lists what an elaboration reads and the
  backlog is not in it; Open has only `--from`; elaboration never promotes, so a `closes` written there
  leaves the row open and `reconcile` skips it; `run-milestone.md` has no step for an upfront milestone.
- Fixing has no home: `/backlog` offers promote, dismiss, resolve, keep and relate
  (`commands/backlog.md:84`), no fix. The sweep loaded `backlog-clear`, whose description is wider than
  its body (an unattended worktree run), and improvised: five named agents, inline suites, no
  `verification` agent or inspector, 33 hand-written resolutions. It fixed 30 rows in 23 commits in 42
  minutes, outside the chain.
- All four UI milestones were accepted at visual round 3 and all five accept rows were fixed the same
  day (`visual.md:292-297` captures one row and schedules nothing).
- Smaller: three rows were stale by sweep time and nothing re-checks a row against later commits;
  `--auto-base-sha` stamps the previous milestone's commit; `finish.md:12`'s template omits the candidate
  id that `--related` needs; 31 of 44 rows have no tags; a tooling defect found in a project run has no
  route to the tooling repo's backlog.

Options the investigator gave: (A) a backlog step in `--elaborate` and in Open: this flow's open rows,
`--area-prefix` hits on the milestone's files, and promoted rows no task closes, shown clustered in one
picker (fix here, attach to a named milestone, leave, dismiss), then `closes` plus
`backlog triage --promote`; a first cut needs no `tomlctl` change, a better one a
`plan emit backlog-candidates` verb. (B) the same check when `/implement-v2` picks an upfront milestone.
(C) the drain mints an in-milestone fix task for self-made debt, under a cap. (D) a `tidy-<n>` milestone
scheduled like `/apply-v2`, ideally through a `backlog schedule` verb modelled on `review schedule`.
(E) an accepted visual round routed to the next UI milestone. (F) a path filter so unrelated rows are
counted, not shown. (G) a staleness list at the milestone commit. (H) a tooling tag with external
promotion. Suggested order: A with the promote step and the two `finish.md` fixes, then C and E, then D.

### Shape: duplication and shared code

Kept as evidence. The work it argues for is `reuse-before-copy`'s: options O2, O5 and O9 below, and the
duplication half of O1 and O6.

- The plan's one large seam (one service writer per entity, from the structure challenge) was
  contracted and held. Everything smaller had no owner. Seven post-flow commits were consolidations
  (+1,087, -1,533 lines); exact 8-line clones are 6.0% of 33,260 added lines (Rust source 0.4%, Rust
  tests 10.8%, web 4 to 7%); 30 duplication findings in the closing review, 13 of them a later milestone
  re-writing an earlier one's code; four copies already disagree.
- Workers reported every one of the seven: 8 of 8 duplication tangentials were real and specific. The
  only exit is the backlog (`finish.md:9`, `plan-worker-deep.md:147`); v1 `/implement` has a same-run
  disposition (`implement.md:299`) that v2 lost.
- The file fence: shared homes (a CLI common module, a test-support crate, the UI primitives) were in no
  row's `files`, and a request is for a file the task cannot finish without
  (`plan-worker-deep.md:66,176`; `write-and-prove.md:227,231`), so copying counted as finishing. None of
  the 9 requests asked for a shared home. Files closure is never proved (`prove.md:17` sweeps renames
  only; `plan-cold-reader.md:20` confines the reader to the task's files): all 7 scope requests and 10
  duplicate-to-stay-in-lane deviations come from it.
- The plan can say "imitate" but not "use": `precedent` is undefined, Write has no factoring pass, and
  `plan check` has no class for it. Two rows carried the same inline-lookup sentence; one was told to
  seed "the way" a known copy does; a visual fix row named a page-local workaround as "the precedent to
  follow" (`visual.md:157,209`).
- No worker rule to search before writing; `plan-worker-deep.md:170` favours imitating the neighbour
  (four identical `login_config()` copies across B, D and E, reported by no one).
- No step after Design looks at the whole codebase's shape, and none across milestones. The table in
  `04-architecture.md` section 3 walks every step.
- The duplication and architecture lenses run only in a review started by hand. `duplication.md:8` has
  no activation signal and `architecture` hangs on `new-seam`; duplication was composed only after the
  user asked for more, architecture never ran, and duplication slices held no test files.

Options the investigator ranked: (O1) same-milestone consolidation rows minted from tangentials at the
drain, before the gate, under a cap: would have prevented all seven consolidation commits where they
arose. (O2) a worker rule "search before you write" with a required `[[reuse]]` note line, and a request
reason for a shared home. (O3) seam records in the plan (owner module, what it provides, owner row,
consumer rows, a grep check) with a factoring pass in Write and in elaboration; `plan check` enforces
owner, files and order; every milestone carries a seam or a recorded "no shared code here" decision;
define `precedent` as read-for-style and add `uses`. (O4) a seam-inventory investigator at Investigate
and at every elaboration, which also reads the flow's open debt rows and upstream tangentials. (O5) a
duplication pass over the milestone's diff before the gate, 10 to 20 minutes a milestone. (O6) flow
reviews always carry duplication and architecture, tests in scope. (O7) the challenger asked "what must
be shared" and rerun at elaboration; overlaps O4, which fits better. (O8) a mini review per milestone or
before each elaboration. (O9) a closing refactor milestone: the weakest, since copies compound.
Recommended order: O1 and O6, then O2, then O3 fed by O4, and O5 only if duplication stays in double
figures. `04-architecture.md` has a table of which real duplication each option would have caught.

### Elaboration and planning

- Elaboration never reads the run record (`elaborate.md:39-55`): D re-assigned the capture-controls
  write that had parked a C task two hours earlier; F's mock contradicted a run-time decision; E's design
  contradicted an enforced lint; the user caught D's settlement design duplicating an existing mechanism.
- Elaborated milestones get no review, no gate and no brief amendment: 21 of 43 planned tasks. F grew
  from 2 rows to 9 while the brief still listed its subject as a non-goal.
- Post-re-check edits were waived and a new task got no cold read (`approve.md:44,59`;
  `cold-read.md:119` is prose only), which caused one gate failure; the session had compacted at 558k
  tokens between Prove and Review.
- `plan drift` counts the flow's own docs (`tomlctl/src/plan/drift.rs:138` against `:232-237`): 290 of
  298 changed files in F, with 10 or more false affected decisions.
- One elaboration nearly fills the context: sessions end at 455k to 520k tokens and `elaborate.md` pulls
  in 122 KB of references.
- Measured as low value here: premise probes (155 greps, none false in about 240 runs) and the plan
  review's second wave (1.63M tokens for 18 findings whose fixes were then waived). Earned their cost:
  the structure challenge, the first review wave, and the cold reads (32 points, all applied), though the
  cold reads catch underspecification and none of the classes that cost run rounds.

### Workers, pool and the closing review

- The pool ran at 1.2 times parallel at `max_parallel` 4; milestone B's 11 tasks ran one at a time for
  73 minutes because rows chain through hub files.
- Milestone D's three L rows (20 to 21 files, 250k to 336k tokens of context) hold 16 of the 43
  confirmed review defects; one task holds 9. No size bound and no self-review step.
- 181 deviations in 60 of 81 notes, 77 with no `means`; nothing downstream reads them. The `siblings:`
  line lists pending rows (`implement-v2-milestone.js:322`), so a worker alone in the tree was told 69
  files were held beside it.
- One closing review over 48,661 lines: the user raised the 16-cell ceiling to 55, then 68; wave 1 used
  111 agents. Only 4 confirmed defects sat on A to C lines that D to F later edited, so late review
  caused little rework of defects; the investigator's advice is a quick correctness and intent-fidelity
  pass per milestone commit with the whole-flow lenses kept for the end, since six full reviews would
  not be cheaper. `implement-v2-engine` never mentions `/review-v2`.
- Orchestrator context averaged 300k tokens and peaked at 563k, with about 287 KB of procedure loaded
  per session and milestones chained in one session (`implement-v2-engine/SKILL.md:69`).

## Unknowns

- copies-cause: Take every copy in shipped code that the recorded duplicate checks named, in the flow reuse-before-copy and in the private project's running flow: what would have prevented each one (the plan naming the code to build on, the plan giving a shared need one builder, the worker's own search, knowing what a task beside it was writing, an owner entry naming the function, or nothing practical), how many fall to each, and which two measures would have prevented the most?
- run-knowledge: Of what a run teaches (what a task built for others, departures from its plan, approaches that failed, granted corrections, the user's answers, outside facts, open debts), where is each recorded, which later reader gets it today (a task beside it, a later task, the planning of a later milestone), where does it stop, which losses cost something in the recorded runs, and what is the smallest reading that would hand the planning of a later milestone what it needs?
- worker-view: What does a worker's view say today about other tasks, running and finished, and about recorded owners, how much of it did workers use in recorded runs, what rule would keep what bears on the task and drop the rest, and what could it be told of a task running beside it, at launch from the store and as that task goes on, at what cost in tokens, waiting and moving parts?
- owner-record: How can the project's record of what already exists name the function or page section that answers a concern, and serve every agent that plans (the planner, the investigators, the challenger) as well as workers: who would fill it, what keeps it right when code moves, how large would it grow, and does it or something cheaper tell a planner which pages, services, tables and general mechanisms an app already has?
- joint-look: What do the stores and verbs allow today for looking at all milestones not yet run as one piece, and for merging, reshaping, reordering and dropping several of them, what is missing, where in the engine's steps does one such look belong given that checkpoints already ask about each milestone, and at which step of a new plan is a feature's shape fixed before anyone has asked whether something that exists could be extended?
- task-size-and-pool: In the recorded runs of the flows since 2026-12-14, how do a task's size (files, effort, context) and its place in a chain relate to its defects, fix rounds, file requests and copies, would a size bound or a proof that a task lists every file it needs have paid for itself, and what would either do to how many tasks run at once?
- what-to-remove: Which steps, questions and texts of planning, elaboration and running have shown the least value in the recorded runs, what does each cost (text read, agents, stops, minutes), and what are the figures today that a later measurement of S14 should be set beside?
- fold-point: settled, `backlog list --touching` and the lookup rule in `in-a-flow.md`, section 1, already filter by path and by reading; a milestone planned upfront gets no look of its own when it starts, since the checkpoint before it has one.
- consolidation-rows: settled, the user's pick under S3; the test a debt must pass and the cap are Design's.
- elaboration-inputs: settled, its first half is asked as run-knowledge, and the user's pick under S2 says which milestones get a review.
- running-tasks: settled, asked as worker-view and copies-cause.
- owner-symbol: settled, asked as owner-record.
- milestone-review: settled, the user's pick under S8.
- backlog-fix-route: settled, the user's pick under S9.
