Verdict: restructure, in four narrow places: one reader for why a row was minted, one stored record per duplicate, a use word on each `precedent` entry, and one shared-code reference; the milestone pool, the schedule, the request path and the owner store keep their shape

```toml sources
read_at = "c22b7f47b59019b67466149b1f442633452c02d8"
dirty = []

[[source]]
path = "tomlctl/src/plan/next.rs"
line = 520
claim = "`several_tasks` tells minted rows apart by the prefixes `gate ` and `duplicates ` only; the same file reads reason prefixes at 254-256, 281, 391 and 427"

[[source]]
path = "tomlctl/src/plan/gate/list.rs"
line = 1263
claim = "`fix_rows` reads the `gate` and `base` reason prefixes with its own scan of the trail"

[[source]]
path = "tomlctl/src/plan/checkpoint.rs"
line = 356
claim = "`visual_fix_rounds` reads the `visual` reason prefix with its own scan of the trail"

[[source]]
path = "tomlctl/src/plan/surface_round.rs"
line = 73
claim = "`look_prefix` and `rounds_opened_by` read the `look` reason prefix with their own scan"

[[source]]
path = "tomlctl/src/plan/holders.rs"
line = 154
claim = "Any pending, in-progress, failed or parked row of the milestone outside the needs closure counts as a holder of a requested path"

[[source]]
path = "tomlctl/src/plan/request.rs"
line = 225
claim = "A path with a holder is denied at once, before the orchestrator sees it"

[[source]]
path = "claude/workflows/implement-milestone.js"
line = 368
claim = "`canStart` tests needs, conflicts, the compile cap and the build cap, with no notion of a task that gives way"

[[source]]
path = "claude/workflows/implement-milestone.js"
line = 377
claim = "`siblings` is every file of every pending and running task, so it holds dependents' files and the task's own shared files"

[[source]]
path = "tomlctl/src/plan/emit.rs"
line = 1394
claim = "`conflicts` is computed from overlapping `files`, so rows with disjoint files never wait for each other's files"

[[source]]
path = "tomlctl/src/tasks/milestones.rs"
line = 207
claim = "While one milestone is started every other runnable milestone is reported `held`"

[[source]]
path = "claude/skills/implement-engine/references/drain.md"
line = 192
claim = "A milestone holding a parked row cannot gate"

[[source]]
path = "claude/skills/implement-engine/references/drain.md"
line = 92
claim = "An edit in no row's files stops the gate"

[[source]]
path = "claude/skills/implement-engine/references/cleanup.md"
line = 62
claim = "Edits of a removed cleanup row stay in the tree and stop the next pre-flight"

[[source]]
path = "claude/skills/implement-engine/references/duplicate-check.md"
line = 30
claim = "Each duplicate is settled by the orchestrator from prose; only a fix row or a report line survives"

[[source]]
path = "tomlctl/src/plan/run_note.rs"
line = 173
claim = "This `find_block` refuses a block that has another fence or prose before it"

[[source]]
path = "tomlctl/src/plan/note_sources.rs"
line = 81
claim = "A second `find_block`, tied to the `toml sources` info string, takes the first match anywhere"

[[source]]
path = "tomlctl/src/plan/check.rs"
line = 875
claim = "The precedent check can only test that an entry is non-blank, and skips rows minted after approval"

[[source]]
path = "claude/skills/plan-engine/references/write-and-prove.md"
line = 245
claim = "`precedent` names what a task `extends or follows`, without saying which"

[[source]]
path = "tomlctl/src/review/schedule.rs"
line = 1081
claim = "The minted fix row's spec carries no precedent and forbids any behaviour change the finding does not name (1127)"

[[source]]
path = "tomlctl/src/plan/view.rs"
line = 944
claim = "The worker view lists only recorded owners touching the task's own files"

[[source]]
path = "tomlctl/src/tasks/update.rs"
line = 627
claim = "`(owns: ...)` notes reach the owner record through the commit stamp, not when the row is done"

[[source]]
path = "claude/skills/review-lenses/lenses/duplication.md"
line = 29
claim = "The lens states its own threshold for reporting a copy, and its own severity classes at 70-72"

[[source]]
path = "claude/skills/research-methods/references/codebase-review.md"
line = 54
claim = "The research method states the rule of three, which the duplicate-check prompt has to override"

[[source]]
path = "claude/skills/implement-engine/references/requests.md"
line = 41
claim = "A path is granted when the task needs the file to reach its outcome, which reuse alone does not meet"

[[source]]
path = "tomlctl/src/cli/dispatch/tests/skills.rs"
line = 193
claim = "A test fails any skill reference over 600 lines"

[[source]]
path = "claude/skills/tomlctl/references/plan.md"
line = 523
claim = "The check-class table starts here in a file of 597 lines"
```

## The drafted structure

Most of this work is extension: the pool, the request path, the owner store and the check step are the right seams. Four things are not, because this change adds a new reader or a new statement to something already spread over several places.

### 1. One reader for why a row was minted

New module `tomlctl/src/plan/origin.rs`. It owns the reason prefixes and one function, `of(tasks, row)`, returning `Planned`, `Gate{round}`, `Base`, `Reproduce{round}`, `Visual{round}`, `Look{round}`, `Duplicates` or `Cleanup`, plus "the latest row of this origin". The private scans in `next.rs`, `gate/list.rs`, `checkpoint.rs` and `surface_round.rs` move onto it. No store key is added: the trail already holds the reason.

**What the change forces without it.** A cleanup row that joins a running milestone (S8) must be told apart from the milestone's own rows by at least four modules, three of which read no origin today:

- `next.rs:520`: `several_tasks` leaves out only `gate ` and `duplicates ` rows. One cleanup row beside a one-task milestone makes the count two, and a duplicate check runs that would not have.
- `holders.rs:154` with `request.rs:225`: a pending or running cleanup row is a holder like any other, so a milestone's own worker that asks for its file is denied on the spot, falls to `failed` with `needs_files`, and waits for the drain. That is exactly the wait S12 forbids, and it also defeats S3.
- `emit.rs:1394` and `implement-milestone.js:368`: launch args carry no mark, and a running cleanup task occupies a slot of the compile or build cap that an own task is then refused.
- the S7 reader, which must count fix rows apart from cleanup rows.

**Refuted if** the plan marks cleanup rows with a stored key instead, or no more than one of those modules turns out to need the distinction.

### 2. One stored record per duplicate

New `[[duplicate]]` rows in `plan.toml`, with the struct in its own `schema_duplicates.rs` as `schema_look.rs` and `schema_request.rs` do it: `milestone`, `source` (`check` or `survey`), `copies`, `home`, `class` (`differs`, `rule-twice`, `passed-over`, `other`), and `outcome` (`fixed` with its task, `deferred` with its backlog id, `dropped` with why, `left` by the user). Two verbs:

- `plan run duplicates`, beside `plan run notes`, `visual` and `look`: records the settled list.
- `plan duplicates --milestone <id>`, read-only: the counts, the times and the later review findings (S7), and the total per area that trips the larger cleanup (S8).

The agent's note gains a `toml duplicates` block, so the orchestrator adds outcomes rather than transcribing prose. The times need no new data: `[[run]]` holds `started`, `finished` and `tasks`, and `[[gate_round]]` holds `at`.

**What the change forces without it.** Today a duplicate exists as prose and leaves a trace only as a fix row's reason or a report line (`duplicate-check.md:30-41`). A dropped or deferred one leaves nothing, so S7's four counts and S8's trigger have no input. Reading the block also forces an edit in existing copies: the note must open `Verdict:` and then the sources block, so a second block is refused by `run_note.rs:173` (another fence came first) and cannot be asked for from `note_sources.rs:81` (fixed to one info string). The next step would be a third block finder. Merge the two into one that takes the info string and whether the block must come first.

**Refuted if** the counts can be derived from the task store and the backlog alone, dropped ones included.

### 3. A use word on each `precedent` entry

Keep the field and its list of strings, and give each entry a form: `call <path>[::symbol]`, `extend <path>[::symbol]`, `follow <path>[::symbol]` or `none found: <search>`. One parser, `tomlctl/src/tasks/precedent.rs`, in the way `FileNote::owned_concern` parses `(owns: ...)`. An entry with no word reads as untyped, so approved plans stay valid.

- `plan check` gains two classes: an entry with no word on a plan being written, and an `extend` whose path the row's `files` do not own.
- `review schedule` fills the entry from the finding's `owner`, or from its edit target.
- The worker view prints the word.

**What the change forces without it.** `write-and-prove.md:245` uses one free string for "extends or follows", and `check.rs:875` can test only that it is not blank, so S4's warning before approval cannot be computed. `schedule.rs:1081` builds a spec with no precedent at all. A new `reuse` key beside `precedent` would leave two fields saying what code a task builds on, which is the fault this work exists to remove. A table instead of a string would touch every reader and writer of the list (`schema.rs`, `add.rs`, `update.rs`, `show.rs`, `snapshot.rs`, `view.rs`) for the same information.

The fix row's constraint "Change no behaviour the finding does not name" (`schedule.rs:1127`) also contradicts the licence to improve a helper. It needs an exception for a finding whose fix is `extend`.

**Refuted if** a path in an `extend` entry often cannot be known at planning time, since the check would then warn on sound plans.

### 4. One shared-code reference, and a second page for the larger cleanup

`claude/skills/implement-engine/references/shared-code.md` states, once each: which copies can cause trouble; which version wins; what an improver may change and must report; that no option is added without a present caller; how far to fold in old copies; and that no fix picks a home a later milestone removes. The others keep only their own step and point to it.

**What the change forces without it.** The threshold for a copy worth acting on is already stated three ways: `duplication.md:29`, `codebase-review.md:54`, and the duplicate-check prompt, which has to cancel the second one ("the method's three-site rule does not apply here", `duplicate-check.md:19`). S5 replaces the threshold, so all three need the edit, and the lens's severity classes (`duplication.md:70-72`) already restate two of S5's classes. The worker rule sits in both worker bodies (line 34), and the planner's at `write-and-prove.md:245-247`.

Two limits. A review finder reads its lens through a pack, so the lens keeps a one-line form of the classes rather than a bare pointer. A worker reads the page only when it finds an original it cannot call as it stands, as it reads `surface-loop.md` only for a surface; what every worker needs is printed by its view.

`references/area-cleanup.md` holds the larger cleanup, apart from `cleanup.md`. That file's rules are the opposite ones: it "never runs after every milestone" (line 3), one round never calls for another (line 19), and its rows sit in their own milestone (section 2).

**Refuted if** the lens pack cannot carry the classes in a line, in which case the lens is the better home and this page points at it.

## The rest, as extension

**Worker view (S2).** Add a "What you can use" block in its own file, since `view.rs` is already 1335 lines. It prints, for each task in `needs`, its files and `(owns: ...)` notes; the `(owns: ...)` notes of `done` rows in the milestone; and general owners. `owner_lines` (`view.rs:944`) cannot show the first two: an `(owns: ...)` note reaches the owner record only at the commit stamp (`update.rs:627`), after every worker of the milestone has finished. A general helper needs no new key: an owner entry with `paths = ["**"]` touches every file through the existing matcher.

**Requests (S3).** Same verb and record. `requests.md:41` gains one ground for a grant: the file holds the original the task would otherwise copy.

**Sibling list (S13).** One expression, `implement-milestone.js:377`: leave out the task's own files and every task tied to it through `needs` or `after`. A task in `conflicts` cannot run beside it either.

**The check on a milestone of review fixes (S6).** `plan next` can stay as it is. It names `duplicates` only after the reproduce and settle steps (`next.rs:316`), so starting the check's agent in the same turn as the reproduce launch makes that later step a join. Copies worth fixing go into a reproduce fix round when one is being minted, and to the backlog otherwise.

**Check classes page.** `plan.md` holds 597 lines and `skills.rs:193` fails at 601, so two new classes and a new verb cannot land there. Move the table from line 523 to `plan-check.md` first. Four links outside `plan.md`'s own contents list point at the anchor: `plan.md:315`, `plan-engine.md:8`, `generated.md:53` and `flow-contract-task-store/SKILL.md:242`.

## The larger cleanup, end to end

1. **Trigger.** A count per area from the `[[duplicate]]` rows, a code review's duplication findings at triage, or a folder the user names. All three enter `area-cleanup.md` at the same step.
2. **Survey.** One `plan-investigator` over the area, with the same block and the same record as the check. Dispatch it while the current milestone gates, so nothing waits for it. Its run step must be milestone-scoped in `stage.rs:95`, or `plan next` lists it as an open run to settle and the pre-flight stops on it.
3. **Admission.** Rows join the next milestone before its launch args are emitted, since no row may be written once a run is live (`run-milestone.md:322`). Admit a row only when its files overlap no row of that milestone and that milestone's gates cover them. Disjoint files give an empty `conflicts` (`emit.rs:1394`), so no own task waits for a file. The rest stays queued for the round before the close.
4. **Giving way.** `launch-args` marks the row; the pool starts own tasks first and does not count marked ones against an own task's cap; `holder` does not deny an own worker a file that only a cleanup row not yet started holds.
5. **Nothing running, or a named folder.** The rows form a `cleanup-<n>` milestone by the existing path.

**One seam the planner must settle.** A cleanup row that fails or parks stops its host milestone from gating (`next.rs:228`, `drain.md:192`). Removing the row does not help once a worker has edited: the edits then belong to no row, which also stops the gate (`drain.md:92`, `cleanup.md:62`), and no worker may revert them. I found no existing exit. A workable rule is to narrow the row to the part that stands and send the remainder to the backlog. It needs a decision before approval, because it is the likeliest way for cleanup to slow a milestone.

## Order

Origin reader, block finder and class page first, as they change no behaviour. Then the duplicate record and the precedent words, then the view and the pool, then the prose, then the larger cleanup.

Seen on the way, for S10's survey: five identical `instant` functions (`next.rs:555`, `checkpoint.rs:482`, `lane.rs:324`, `run_report.rs:172`, `gate/list.rs:1289`); the two `find_block` functions, which already differ; and the `implement:` step prefix written in ten files under `tomlctl/src/plan/`, five as a private constant.

## Coverage

**Read in full:** `duplicate-check.md`, `cleanup.md`, `requests.md`, `run-milestone.md`, `drain.md`, the implement engine's `SKILL.md`, `reentry.md`, `plan-next.md`, `owners.md`, `plan-milestone.md`, `duplication.md`, `plan-worker-lite.md`, `implement-milestone.js`, and `next.rs` without its tests.

**Read in part:** `view.rs`, `emit.rs`, `holders.rs`, `request.rs`, `check.rs`, `schedule.rs`, `milestones.rs`, `stage.rs`, `update.rs`, `run_note.rs`, `note_sources.rs`, `checkpoint.rs`, `gate/list.rs`, both `schema.rs` files, `concern_owners.rs`, `write-and-prove.md`, `apply-rows.md`, `checkpoint.md`, `finish.md`, `replan.md`, `report.md`, `in-a-flow.md`, `codebase-review.md`, `triage-and-close.md` and the apply engine's `SKILL.md`.

**Not checked:** how a finding is tied to a milestone for S7's last count, how the lens pack is cut, and the Pi port of the Workflow host. Nothing was built or run.

**Ruled out:**

- **A cleanup milestone running beside another.** The schedule holds every other milestone while one is started (`milestones.rs:207`), and the lane check, the gate and the commit each assume one milestone's edits in the tree.
- **A separate Workflow for cleanup.** Two pools would not see each other's files; one pool already orders by `conflicts`.
- **A `/review` run as the survey.** It would give stored findings for nothing, but it carries floor lenses, verification waves and a user triage, and its duplication lens passes over copies the change did not add (`duplication.md:51`). A cleanup that starts by itself cannot wait on that.
- **A new store for duplicates.** They belong to one flow's milestone and are committed with it; `plan.toml` already holds records of that kind.
- **Leaving duplicates in prose and counting fix rows.** It loses the dropped and deferred ones.
