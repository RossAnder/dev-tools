# v2-carry-forward

> Draft opened 2026-12-06 to hold this plan's context. No interview has been held: the Intent below is
> the user's request only, and the Success criteria are a proposal to confirm in the interview before
> anything else is written. Plan 3 of three; see Background.

## Intent

- The user, 2026-12-06, on the private project's run: "fold recorded backlog items into later plan elaborations
  for triage and fixing", and "better overarching consideration for clean and DRY architecture over many
  distinct implementations". Then: plan "optimal fixes and improvements or overhauls".
- Copies and shared code moved to the flow `reuse-before-copy` on 2026-12-27, by the user's pick. What
  stays here is the backlog during a flow, what an elaboration reads, and a route for fixing backlog
  rows.

## Non-goals

Proposed, to confirm in the interview:

- Gate command lists, worker test and format checks, the base tree, the worker view's size: plan 1,
  `v2-verify-early`.
- The visual pass, builder captures, judges and layouts: `ui-design-path`, which replaced plan 2,
  `v2-visual-loop`, on 2026-12-23.
- Duplicated code, shared helpers and who owns them: `reuse-before-copy`.

## Scope budget

Not set. Agree it in the interview. This plan touches the most engine text of the three, and a
milestone that edits the engine skill running it has no rule yet (dev-tools backlog B-d05d1f05).

## Success criteria

Proposed, not yet agreed with the user:

1. When a milestone is elaborated or started, the open backlog rows that bear on it are put to the user
   for triage, and a row picked for fixing becomes a task that resolves it when the milestone commits.
2. An elaboration is written from what earlier milestones actually built and recorded, not only from
   the plan's own records, and an elaborated milestone is checked as an upfront one is.
3. A debt other than duplication that a worker reports in its own milestone is fixed in that milestone,
   within a cap, and is not left for after the flow.
4. Struck on 2026-12-27: shared things and their owners are `reuse-before-copy`'s.
5. Architecture is judged while the flow runs, not only in a review started by hand at the end.
6. Fixing backlog rows has a route through the v2 chain, with its gate and its automatic resolution.

## Background

Plan 3 of three from the post-mortem of one flow of a private project
(2026-12-05 and 12-06, run on dev-tools `923b8f4a`). The findings for all three plans are in
`docs/flows/v2-verify-early/notes/postmortem-digest.md`: sections 4 and 5 and rows W4 to W6 for this
plan. The full evidence is the raw reports `03-backlog.md`, `04-architecture.md`, `06-planning.md` and
`07-workers-review.md`, kept on the authoring machine only in the git-ignored
`.implement-v2-runs/postmortem-2026-12/`; read them before Design. The split and its order are the
user's decision of 2026-12-06.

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

Candidates, to be confirmed or settled by reading before Investigate:

- fold-point: where the backlog is read (Open, each elaboration, each milestone start), what filter keeps the picker small, and whether it needs a `tomlctl` verb or only engine text.
- consolidation-rows: the test a tangential other than a copy must pass to become a fix row in its own milestone, the cap, and how the user sees what was minted.
- elaboration-inputs: what an elaboration must read from the run record and the built code, at what context cost, and whether an elaborated milestone gets a review or only a cold read.
- milestone-review: a quick review per milestone commit, a duplication pass before the gate, or lenses added to the closing review only; cost per milestone against what each would have caught.
- backlog-fix-route: a `tidy` milestone scheduled like `/apply-v2`, and what a `backlog schedule` verb must do.
- task-size-and-pool: whether a size bound and a files-closure proof belong here, and what they do to parallelism.
- self-edit: the rule for a milestone that edits the engine skill running it (B-d05d1f05), since this plan edits all three engines.
