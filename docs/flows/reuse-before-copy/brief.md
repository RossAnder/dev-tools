# reuse-before-copy

## Intent

Work run through this harness leaves one version of each function, rule and message: the better one,
wherever it started. Where existing code or wording nearly does what new work needs, there is licence
to improve it and move its users over, so that no old, inferior copy of the same thing stays behind.
That is the user's wish of 2026-12-27.

Today most copies are made because nobody told the worker what exists, or because it could not reach
it: of 403 duplicates found by 31 checks in four repositories, 189 copied something that was already
there and 111 copied a task the writer had waited on. So a worker is shown what it could use, may get
the file and may improve what it finds; a plan or a review fix says plainly whether code is to be
called, extended or only followed; and the duplicate check, now the last net and not the first, spends
its effort on copies that can cause trouble.

Copies that already exist are cleaned up too. This repository's own are surveyed and removed as part
of this work. And where the harness meets extensive duplication, in any project, a larger cleanup of
that area starts by itself, beyond what the usual check does: the search for copies runs beside the
main work, and the fixes follow as a short milestone of their own.

The user would call this a failure if, after a month of use, any of these were true:

- old and new versions still turn up side by side in reviews;
- milestones take noticeably longer because of cleanup nobody asked for;
- shared helpers are bloated with options so that everyone can use them;
- changes to working code have to be undone.

Items taken in, each written up under Background:

- B-10e597c3: nothing says a worker may improve existing code, so a better version is written beside it
- B-7d6c91ca: no worker is told to look first, or that it may request a helper's file to call it
- B-23006153: a worker sees only the ids of the tasks it needs, not what they built
- B-78dd28da: a home built earlier in the same milestone reaches no sibling's view
- B-5d5461d5: a task that writes new files is not shown the recorded owners of general helpers
- B-a1034a17: a task's `precedent` does not say whether to call, extend or follow
- B-87ebb1f8: a review fix worded "as X does" becomes a task that copies X
- B-152f2d5c: the check wants one fix task per duplicate, however small
- B-e9511a9e: the check can name a home that a later milestone removes
- B-60a0acac: the check is not given the copies workers already reported
- B-eae13d71: nothing records what a check found, fixed and dropped
- B-cb9fb9eb: when the check runs on fix and cleanup milestones
- B-7fec0083: a worker's siblings list names files no other task can hold beside it
- B-8c7d8ba0: no way to look at a whole subsystem for copies; taken for duplication only
- B-d793de7b: base64 encoding is written twice in the workspace
- B-a13f8795: the milestone drop verb holds its own copy of the milestone lookup
- B-95808fe7: the cleanup round before a close is usually empty; taken for leftover copies only
- B-14c96cf2: the plan reference page has three lines left under its limit, and this plan needs more

## Non-goals

- A text-similarity gate, or any other gate that blocks work on a count of copies.
- Tidying copies in tests and prose that agree with each other.
- Generalising a helper for callers that do not exist yet.
- Restructuring code for any reason other than leaving one version of something. The architecture,
  hygiene and test-size parts of a whole-subsystem review (the rest of B-8c7d8ba0) stay out.
- Small hygiene findings in the cleanup round before a close, the other half of B-95808fe7.
- Cleaning other projects from this flow. Theirs is cleaned when the larger round runs there.
- Proving the effect inside this flow. It records the figures; the comparison waits for three feature
  milestones of real use, and a backlog item asks for it then (B-c3b389d3).
- The rest of the draft `v2-carry-forward`: folding backlog items into later milestones, what an
  elaboration reads, and a route for fixing backlog items.

## Scope budget

No size was set. All work is in this repository: engine and agent text under `claude/`, and `tomlctl`
only where a view, a check or a count needs it. What each milestone adds to the harness is stated in
the plan and judged at approval. The larger cleanup round has its own size limit, set in Design from
the evaluated checks.

## Success criteria

- S1: When a task needs something that nearly exists, the finished milestone holds one version of it,
  the better of the two, and its earlier users now use that one.
- S2: Before a worker writes anything, it can see what the tasks it waited on built, what the finished
  tasks beside it now own, and which modules own the project's general helpers; its note says what it
  looked for and what it found.
- S3: A worker that finds an original it cannot call as it stands can get that file during its run for
  the sake of reuse alone, so a known original is no longer copied and reported as a side finding.
- S4: A plan's task and a scheduled review fix say of the code they build on whether to call it, extend
  it or only follow its shape, and a plan whose task is to extend code it does not hold is told so
  before approval.
- S5: The duplicate check sends to a fix only copies that can cause trouble: they already differ, a rule
  or query in shipped code is written twice, or shipped code passes over a helper it could have called.
  The rest go to the backlog, where the cleanup round before the flow closes picks them up, or are
  dropped with a count; and no fix moves code into a home that a later milestone removes.
- S6: On a milestone that applies review fixes, the duplicate check runs beside the check that the
  findings are gone and adds no fix round of its own; a copy found when no round is due waits for the
  cleanup round before the close. The one exception is a copy those fixes wrote that already behaves
  differently from the original: it is repaired before the commit.
- S7: One command shows, for any milestone, how many duplicates were found, fixed, deferred and dropped,
  what time the check and its fixes took, and how many duplication findings a later code review raised
  there.
- S8: When a duplicate check or a code review finds extensive duplication in an area, a larger cleanup
  of that area starts by itself within a set limit: it is surveyed beside the work and cleaned in a
  short milestone of its own. The report says what it covers, the user can stop it, and a cleanup task
  that fails is taken out with its edits saved so that no other milestone waits for it.
- S9: The user can name a folder, get a list of its copies that a second agent has checked, and pick
  which are removed, with nothing else to set it off and no plan open.
- S10: This repository's existing copies have been surveyed, and the ones worth removing are gone, the
  base64 encoder and the milestone lookup among them.
- S11: An improved helper or message leaves no existing user of it worse off, each change its users can
  see is named in the milestone report, and nothing gains an option that no present caller uses.
- S12: Milestones do not get slower: the check and its fixes take a smaller share of the time to a
  milestone's first gate than the 15% the same measure gives for the 31 checks evaluated on
  2026-12-27, and no cleanup task runs among a milestone's own tasks.
- S13: The files a worker is told to leave alone are the ones another task can hold while it runs, and
  never its own.
- S14: Each rule this adds is stated in one place that the others point to. The one exception is a text
  whose reader never opens a second file, such as a review lens, which keeps a one-line form.

## Background

**The user's picks in the interview, 2026-12-27.**

- The duplicate check stays on fix and cleanup milestones. On a milestone that applies review fixes it
  runs beside the reproduce check, and both feed one fix round; a cleanup milestone keeps it as today.
  The evaluation's own figures did not support skipping: about 5 minutes per worthwhile catch there,
  against about 4 on the other milestones (B-cb9fb9eb).
- A worker may improve a helper or a message in a way its existing users see, without asking; the
  milestone report names what changed. The user is asked only when an existing caller would lose
  something or the change is hard to undo.
- A worker that improves a helper requests the files of the other old copies it finds and folds in each
  one it is granted. A copy in a file another running task holds goes in its note, for the duplicate
  check to pick up.
- This plan takes over the parts of the draft `v2-carry-forward` that cover shared code and copies, and
  strikes them from that draft's brief.
- Asked what the work should refuse, the user widened it instead: "i want clean up of existing now too.
  the more focussed pursuit of systemic cleanup could be triggered where extensive duplication is
  detected and an additional round could run in parallel with the main work (this would be beyond the
  usual duplication cleanup)."
- **What this plan cleans itself:** this repository, surveyed first (tomlctl, glimpse and the harness
  prose), the two known copies included: base64 encoding (B-d793de7b) and the milestone lookup
  (B-a13f8795). Other projects get theirs when the larger round runs there.
- **How the larger round runs:** its tasks join the running milestone, on free worker slots and on files
  no other task holds, and land in that milestone's commit. The user chose this over a separate tree
  with its own commit, knowing that a cleanup failure then holds up the milestone's gate.
- **How it starts:** by itself, within a size limit, and the milestone report says what it covers. What
  exceeds the limit goes to the backlog. The user can stop it at any time.
- **What sets it off:** the duplicate check's count, a code review's duplication findings, and the user
  naming a folder or subsystem, which also covers B-8c7d8ba0 for duplication.

**Settled with the direction and at the second read-back, 2026-12-27.** The larger cleanup is at most
four small tasks and runs once per folder and flow. It is set off by six copies of older shipped code
in one check with four in one folder, or by four duplication findings of one code review in one
folder. With no next milestone it becomes a short one of its own before the close. This repository's
own copies are a deferred milestone, elaborated from a survey the user picks from.

**Changed at the plan review, 2026-12-27.** These replace the picks above where they differ.

- The larger cleanup's fixes no longer join the next milestone. The review found nine faults in the
  joining, six of which could keep that milestone from finishing, and the user chose a short milestone
  of their own instead. The survey still runs beside the work.
- On a milestone of review fixes, a copy those fixes wrote that already behaves differently is repaired
  before the commit, even when no fix round is otherwise due.
- The time to beat is 15%, which is what the new command's own measure gives for the 31 checks. The
  18% first written counted waiting time the command does not.

**B-10e597c3.**

Problem: The rules send a worker to existing code to extend or follow, and none says it may improve that code. A worker that needs a little more than a helper gives, or words a message better, writes its own version and leaves the old one to its callers. The duplicate check then sides with the old one: its prompt calls code from before the change 'a home to point at, never a finding', it mints a fix row only 'with no behaviour changed', and its example row says 'Change no accepted or rejected input'. So the newer version is folded back into the weaker one, or both stay. In an evaluation of 31 duplicate checks across four repositories (22 to 27 December 2026), 189 of the 403 duplicates copied something that already existed, only 32 of those originals could be called as they stood. Another 78 were private but sat in the task's own files, so the worker could have widened them and wrote a copy instead. In 33 of the 403 the copies already differed.

Proposal: The user's wish, given on 2026-12-27: where existing code could have been reused, give licence to enhance it, so that no old, inferior copy of the same function or wording is left behind. Write that as one rule and have each place below point to it. The rule: when something existing nearly does what a task needs, improve it, move its callers to it, and leave one version, the better of the two wherever it started. Enhancing covers making it visible, adding a parameter, handling more cases, moving it to a shared module, and rewriting its text. Two limits: no existing caller is left worse off, with any change it sees recorded as a deviation, and nothing is generalised beyond what a present caller needs. The places: (1) the `precedent` and shared-capability rules in write-and-prove.md, so a plan can ask for the improvement; (2) step 7 of the shared procedure block in both plan-worker bodies; (3) duplicate-check.md, whose note should say which copy is better and why, whose fix row keeps that one even when it is the new one, and whose 'no behaviour changed' becomes 'no caller left worse off'; (4) the edit forms of the duplication lens, so that review fixes do the same.

Value: One current version of each function and message. Without it, reuse means settling for the older version, and each later reader has to work out which copy is the good one.

Settled by: Whether later duplicate checks and reviews still report a newer version standing beside an older one of the same thing.

Evidence: `notes/backlog-B-10e597c3.md`

**B-7d6c91ca.**

Problem: The worker procedure has no step that searches for a helper, query, shared component or message before adding one. The request rule covers a path 'the work needs to edit, never one it only reads', which says nothing of a private helper that would be callable after a one-word change. The orchestrator's side has the same gap: it grants a path only when the task needs it to reach its outcome, and a task can always reach its outcome by copying. Run notes from three projects show six tasks that found the original, copied it because it was private or outside their files, and reported the move that would have avoided the copy as a tangential discovery. The duplicate check then found the same copies and minted that move as a fix task.

Proposal: Add a step before the first edit, in the shared procedure block of both plan-worker bodies: for each helper, query, shared component or message the task is about to add, search the tree, the whole owner record and the files of the tasks it needs, and say in the note what was searched and found. When the original exists but cannot be called as it stands, put its file in the task's one request, with a `why` saying it will be widened and called. Say in requests.md that reuse is enough reason to grant such a path. A copy is written only when the request is denied, and is then recorded as a deviation naming both places.

Value: A copy that is never written costs nothing, while one found later costs a share of a check, a fix task and another round of worker checks. Searching alone would not do it. Of 189 duplicates that copied something already there, 32 originals could be called as they stood, 76 were private and outside the task's files, and 78 were private inside them, so the request and the licence to widen matter as much as the search.

Settled by: Whether run notes still report a known original as a tangential discovery instead of requesting its file.

Evidence: `notes/backlog-B-7d6c91ca.md`

**B-23006153.**

Problem: The worker view prints `Needs` as a list of ids. What those tasks built is in their run notes as prose, which nothing tells the worker to read. A contract prints what it provides, but only what the plan foresaw. In an evaluation of 31 duplicate checks across four repositories (22 to 27 December 2026), 111 of the 403 duplicates were in a task that waited on the very task holding the original. Copies between tasks running side by side, which the check was written for, came to 15.

Proposal: Add a `[[provides]]` entry to the run note's block, one for each function, query, component or message another task could use, with its symbol, its file and line, and a few words on what it is for. In the worker view, print under `Needs` each needed task's title and its provides entries. Read them from the needed task's run note, since attempts are recorded in plan.toml only at the drain and a dependent task starts before that. Add a line to the worker procedure: use what is listed, and improve it where it falls short.

Value: More than a quarter of all duplicates found are of this kind, and the information already exists when the second worker starts.

Settled by: The share of duplicates between a task and one it needed, before and after, over two or three milestones of similar size.

Evidence: `notes/backlog-B-23006153.md`

**B-78dd28da.**

Problem: An `(owns: <concern>)` file note becomes an owner entry at the milestone's commit, so while the milestone runs its later tasks see none of the homes its earlier ones made. In milestone B of ui-design-path, 16 of the 19 duplicates found were copies written within the milestone itself, many of them in a later task's file beside an earlier task's module.

Proposal: Have the worker view also list the `owns` notes of the milestone's done rows, marked as not committed yet. The notes are already in tasks.toml, so nothing new has to be stored.

Value: Most duplicates the check finds are of this kind, so this is where fewer fix tasks can come from. It will not stop all of them, since a note names a module and not each function in it, and some copies were made inside one task. Across four repositories, 111 of 403 duplicates were in a task that waited on the one holding the original, 15 were between tasks running side by side, and 83 were inside one task. The owns notes cover the homes a plan foresaw; what a task built without a plan for it needs its run note to say so.

Settled by: The share of duplicates written within the milestone, before and after, over two or three milestones of similar size.

Evidence: `notes/backlog-B-78dd28da.md`

**B-5d5461d5.**

Problem: `owner_lines` prints only the owner entries whose paths touch the row's own files. In milestone B of ui-design-path two workers each wrote the whitespace fold by hand in the new design module, although the owner record names tomlctl/src/convert.rs as its home. Their views listed one owner, the capture module, because no path of the convert.rs entry lies in the new folder. The duplicate check found both copies afterwards, and a fix task had to take them out.

Proposal: For a row that creates files, also print the owners whose module lies in the same crate or top-level folder, by concern and path alone. The whole record was 25 entries on 2026-12-24, so the list stays short.

Value: A copy that is never written costs nothing, while one found later costs its share of a check, a fix task and a second round of worker checks. Across four repositories, 189 of 403 duplicates copied something that already existed, and in 97 of those the original was outside the files of the task that wrote the copy, where a match by the task's own paths does not reach unless the entry's recorded paths happen to cover them.

Settled by: Whether a later milestone that adds a module still rewrites a helper the owner record names.

Evidence: `notes/backlog-B-5d5461d5.md`

**B-a1034a17.**

Problem: `precedent` names code the task 'extends or follows', and does not say which. The worker cannot tell code it should call from code it should imitate, and nothing checks that code it should call can be reached from the task's files. Task text has the same fault: one task was told to use a scoped thread pool, with no mention that the project already had a helper doing exactly that, and the worker wrote a second one. The one automatic check, `plan/spec-no-precedent`, only tests that the field is filled.

Proposal: Have each `precedent` entry open with `call`, `extend` or `follow`. `extend` puts the original's file in the task's `files`, with licence to improve it. `call` means it can be used from the task's files as it stands; the cold reader opens it and says so, or the entry becomes `extend`. `follow` is for shape only, never for logic. Task text that says 'as X does' about logic is written as call or extend instead. Add a `plan check` warning for an `extend` entry whose file is not in the task's `files`. When several tasks will ask the same question, such as which records count, name the one function that answers it in each of their precedents.

Value: The plan is the cheapest place to settle this: it already knows both the original and the task, and one line in the row replaces a fix task later.

Settled by: The share of duplicates whose original the task's own spec had named, before and after.

Evidence: `notes/backlog-B-a1034a17.md`

**B-87ebb1f8.**

Problem: `review schedule` carries a finding's fix text into the task, and a worker does what the text says. In the milestones evaluated, one fix said to bound a wait 'as' another module's save does, one to add the same condition to six views, and one to put a rule in two places. Each worker did so, and the duplicate check of the same milestone reported the copies. The fields that would prevent it exist, `fix_files`, `owner` and `owner_concern`, but the finder rules ask for `owner` only when the fix is itself about duplicated logic or facts, which a fix worded this way is not. A scheduled row also names no `precedent`, by design.

Proposal: Add a rule to review-method for the `fix` and `edit` fields: a fix that needs logic the project already has says to call it, or to improve it and call it, names its file in `fix_files`, and sets `owner` and `owner_concern`. A fix that applies one rule at several sites names the one place the rule will live. Have `review add` print an advisory when a fix says 'as X does', 'same as' or 'mirror' and names no owner. Have `review schedule` fill the task's `precedent` from the finding's `owner`.

Value: Fix milestones are where the check finds the least worth fixing, and some of what it finds there is what the fix text asked for.

Settled by: Whether a fix milestone's duplicates still trace back to the wording of its findings.

Evidence: `notes/backlog-B-87ebb1f8.md`

**B-152f2d5c.**

Problem: The rule was written for a few duplicates. One milestone brought 19 over the same handful of files, where 19 tasks would have queued behind each other and compiled each time. The orchestrator put them into four tasks by the files they share, against the letter of the rule. The step also lets a duplicate be dropped only when the copies merely look alike, so a one-line fold and a test helper have to be fixed like a rule whose copies could give two different answers. An evaluation of 31 checks across four repositories (22 to 27 December 2026) shows the cost: of 403 duplicates, 75 were rated clearly worth fixing, 156 marginal and 172 not worth it, and 96 of those 172 were fixed all the same. Test set-up and prose made up 142 of the 403 and 4 of the 75. The longest fix rounds, 17 to 26 minutes, were mostly rows sharing files and so running one after another.

Proposal: Before the gate, mint a fix row only for a duplicate that passes one of three tests: the copies already differ, in what they do, in what a user reads, or because one is plainly the better version; a rule or a query in shipped code is written twice; or shipped code passes over an existing helper it could have called. Have the note name the test each finding passes, or none. Copies in tests and prose are left alone unless they differ. Put the others that still deserve a fix into backlog items for the cleanup round, one per group of files, and drop the rest with a count in the report. Where copies differ, the row keeps the better one, wherever it started. Let one fix row take every duplicate that shares its files, with one grep for each.

Value: Fewer compiles and shorter fix rounds, with the effort going to the copies that can cause a fault. On the 403 rated duplicates these tests keep 55 of the 75 worth fixing and 14 of the 172 that are not. The tests were drawn from that same data, with a copy that is only the better version not yet counted as differing, so expect somewhat different figures on new milestones.

Settled by: The share of fix rows rated worth their task over the next two or three feature milestones.

Evidence: `notes/backlog-B-152f2d5c.md`

**B-e9511a9e.**

Problem: The agent is given the milestone's files and nothing of the plan ahead. In ui-design-path it chose the old visual pass's module as the home of a payload check, although the plan's last milestone removes that pass. The orchestrator noticed only because it listed the later tasks holding the file.

Proposal: Before minting a fix row, list the pending rows of later milestones that hold its home, and choose another home when one of them removes or replaces the module. The listing is already needed to order those rows after the fix, so only the choice of home is new.

Value: Avoids moving a helper twice, or building new code on code that is about to go.

Evidence: `notes/backlog-B-e9511a9e.md`

**B-60a0acac.**

Problem: A worker that knowingly copies something often says so in its note, with the original's place and the move that would remove the copy. The drain has recorded those entries in plan.toml by the time the check starts, but the check's prompt names only the milestone's files. Its agent finds the same copies from the diff, and can miss one the note had spelled out.

Proposal: Before the dispatch, read the `tangential` and `deviations` entries of the milestone's recorded attempts and add those that report a copy to the question, as places to look and not as findings. The agent still confirms each one in the code.

Value: A shorter check that starts from what is known, and a worker's report of a copy leads somewhere.

Evidence: `notes/backlog-B-60a0acac.md`

**B-eae13d71.**

Problem: The run record of the step holds its times and an outcome of ok. The number found stands only in the note's prose, and what was dropped or left stands nowhere unless the report happens to say so. The first three live runs found 7, 7 and 19, which had to be gathered from two notes and a commit message. The evaluation of 27 December 2026 had to rebuild the figures for 31 runs by reading every note, the reason of every fix row and the run times, with four agents to sort the findings.

Proposal: Let `plan run finish` take the counts found, fixed, deferred, dropped and left for a `duplicates:<id>` step, with how many passed each test for fixing before the gate, store them on the run, and print them with the time the step and its fix tasks took. Beside them, print how many duplication findings a later code review raised on the same milestone.

Value: The step was added on the understanding that it would be judged after a few flows. With counts and times that judgement takes one query. The figures to compare against, over 31 checks: 18% of the time from a milestone's start to its first gate, 26 checks followed by a fix round, 116 fix rows, and 75 of 403 duplicates clearly worth fixing.

Evidence: `notes/backlog-B-eae13d71.md`

**B-cb9fb9eb.**

Problem: The step is skipped only for a milestone of one task. In an evaluation of 31 duplicate checks across four repositories (22 to 27 December 2026), 15 of the checks were on fix or cleanup milestones. They took about 99 of the 328 minutes the step and its fixes cost, and 20 of their 148 duplicates were rated clearly worth fixing, against 55 of 255 on the other milestones. Most of these milestones hold small, separate edits to code that already exists, so there is less new logic to compare.

Proposal: Have `plan next` leave out the step for a milestone whose `support` is `apply`, `settle` or `cleanup`, and leave its copies to the duplication lens of the next code review. That lens is needed anyway: later reviews raised 53 more duplication findings on milestones the check had already passed. If the step stays on these milestones, run it beside the reproduce check, since neither edits code.

Value: Saves about 30% of what the step costs. The price is that roughly a quarter of the worthwhile catches wait for a later review, or are missed when none is run.

Settled by: The user's pick between skipping, keeping, and running it beside the reproduce check.

Evidence: `notes/backlog-B-cb9fb9eb.md`

**B-7fec0083.**

Problem: The pool builds the list from every pending task plus those in flight. A pending task that waits on this one, or shares a file with it, cannot run beside it, yet its files are listed. So a worker is told that files it holds itself belong to others, and at least six run notes complain of it. The worker rules say to leave sibling files alone and to put a failure that names only them down to another worker, so a worker that takes the list at its word could pass over its own breakage. Workaround: a file in the task's own `files` is the task's, whatever the list says.

Proposal: Leave out a pending task that waits on this one, directly or through others, and one whose id is in this task's `conflicts`. Keep the other pending tasks, since they can start while this one runs. As a guard, drop any of the task's own files from the list.

Value: The list means what the worker rules say it means, and workers stop spending time on the contradiction.

Evidence: `notes/backlog-B-7fec0083.md`

**B-8c7d8ba0, for duplication only.** No review mode looks at a whole subsystem: a review's size
follows the changed lines, a glob over 200 files is refused, and the duplication lens skips copies the
change did not add to. Its proposal is a sweep over a named subsystem that sizes its cells by file
count. It asks that the new mode be weighed against the harness's own growth.

**B-d793de7b.** `tomlctl/src/plan/page.rs` and `glimpse/src/clipboard.rs` each hold a private `base64`
function with the same doc line and the same test. Proposal: export one from tomlctl's library, which
glimpse already links, and drop glimpse's copy with its test.

**B-a13f8795.** `milestone_index` in `tomlctl/src/plan/milestone.rs` is the shared lookup, and
`tomlctl/src/plan/drop.rs` still finds the row and words the refusal itself.

**B-95808fe7, for leftover copies only.** The round's queue is the flow's open, ready backlog items
tagged `cleanup`, and in one driven project a single item was ever tagged. The check's leftovers worth
fixing get the tag, so the round takes them under its own limit.

**B-14c96cf2.** `claude/skills/tomlctl/references/plan.md` holds 597 lines and a test refuses more than
600. Proposal: move the check classes, the part that grows with every flow, to a reference of their
own, link it from plan.md and the `tomlctl` skill's list, and point the finding-class test at it.

**Earlier work.** The flow `accretion-guards` added the owner record, the duplicate check and the
`precedent` rule. The draft `v2-carry-forward` holds a study of one private project's flow whose
section "Shape: duplication and shared code" bears on this plan: every one of seven later
consolidations had been reported by a worker first, and no worker asked for a shared home's file.

## Unknowns

- join-pool: settled: they do not join one. The larger cleanup's tasks run as a short milestone of their own, and the survey for them runs beside the work (decisions D1, D8, D9).
- worker-knowledge: settled: all three can be read from disk when a task starts, a needed task's from its run note (decision D12).
- check-mechanics: settled: `plan next` names the second check beside the first, and every duplicate becomes a stored row that a verb of its own counts (decisions D4, D15, D17).
- trigger-data: settled, by counting the 403 rated duplicates of the 31 checks. "Copies of older code" are those whose original existed before the milestone, in shipped code. Six or more of them in one check, with four or more in one folder, holds for 8 of the 31 checks, in 3 of the 7 flows; a limit of five without the folder rule holds for 14, which is too often to call extensive. One larger round per folder and flow keeps it to five or six rounds over those seven flows. The three tests of B-152f2d5c pass 123 of the 403: 55 rated worth fixing, 54 marginal and 14 not. The rated data and its scripts are kept on the authoring machine only, under `.implement-runs/reuse-before-copy/evaluation-2026-12-27/`.
- named-sweep: settled: a copies-only form of `/review` with `/apply` for the fixes, with no new agent, verb or store (decisions D3, D9).
- reuse-wording: settled: only glimpse reads a precedent as a path, and an entry with no use word stays legal (decisions D13, D14).
