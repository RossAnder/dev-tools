# flow-steering

## Intent

Long flows stay pointed at what the user wants. A flow may have many milestones and leave later ones open, but each one serves the flow's goal, and the user gets a say at the points where the direction could change. Work that is worthwhile but does not serve the goal has a good home in the backlog, where it is easy to find, judge, take up or turn down.

Three things make that true:

1. **A backlog worth using.** An item can be corrected, holds its detail in a form a reader can act on, and says both what it is and what it needs next. A direction is a proposal the user can take, park or reject in one pick, and a rejected one is not proposed again. Items are looked up and settled as part of the work that touches them, not only when someone runs a triage.
2. **Planning that keeps to the goal.** The goal is sharp enough to say no to something. Each milestone serves a success criterion; work that serves none is offered as a backlog direction. The aim is focus, not a smaller or shorter flow.
3. **Checkpoints between milestones.** Where the finished work is the base for later work, or the run was rough, or it raised significant side findings or open questions, the user is offered a pass that reviews the work not yet reviewed, clears related items, and reconsiders the rest of the flow against the goal.

## Non-goals

- Shorter or smaller flows, or a cap on milestones.
- A checkpoint that runs without the user's yes, or a stop after every milestone.
- Cleaning up the other repos' backlogs. The step that migrates and triages a repo is built here; the round over each repo follows this flow.
- Editing item text, detail or classification in glimpse.
- The report and question rules, done before this flow (commits 715e73ab and b9b4ef9f).
- Keeping the old backlog format readable beside the new one.

## Scope budget

The `tomlctl backlog` group and its store, the capture kinds the inputs store accepts, `review run start`'s bounds, the `tomlctl plan` verbs and checks that record what a milestone serves, drop one and report what a checkpoint rests on, the plan, implement, review and apply engines' text, the agents' side-finding format, the backlog skills and `/backlog`, and glimpse's backlog view. The existing engines are joined together for a checkpoint; no new review or apply system is written.

## Success criteria

- S1: Any field of a backlog item can be corrected in place, and its id and every link to it stay the same.
- S2: An item shows what it is (defect, debt, direction, question) and, separately, what it needs next (ready, needs a decision, needs investigation, or waiting on something it names), with its problem, proposal, value and what would settle it readable on their own.
- S3: A direction can be taken, parked or rejected in one pick, at the command line through the agent or in glimpse. Proposing a rejected direction again finds the rejection and its reason first.
- S4: Before an item is added, the likeliest existing matches are shown to be read, with a rejected one's reason. A known problem seen again under different wording is recorded on the existing item instead of minting another; the agent decides that, never a score.
- S5: Opening a plan and closing a milestone each look up the open items on the ground they touch. Old items are put forward for treatment in the plan. An item proved fixed, or whose subject is gone, is closed with its evidence and named in the debrief; nothing is closed on a judgement of value without the user.
- S6: New items a run raises are sorted: clear, small fixes in code the flow touched, changing no behaviour or direction, go to an automatic cleanup round; the rest are raised with the options to address them now, in a later milestone or in a later flow, or to reject them.
- S7: The automatic cleanup round runs at an accepted checkpoint and before a flow closes, as one gated milestone.
- S8: Every milestone of a new plan names the success criteria it serves. One that serves none is never refused: it is put to the user, who adds a criterion, keeps it as support work, or sends it to the backlog. Fix and cleanup milestones are exempt. The approval screen puts deferred milestones to the user as a choice, and a milestone added later that widens the goal is said to.
- S9: At a milestone boundary that meets the conditions in the Intent, the user is offered a checkpoint with the reason. The run pauses for the answer only when the next milestone builds on that work; otherwise it carries on and the offer is in the debrief.
- S10: An accepted checkpoint reviews only the milestones not yet reviewed, applies the user's picks before later milestones run, and then puts to the user, for each remaining milestone, whether to keep, reshape, drop or move it to the backlog, with any additions worth making and why.
- S11: A repo whose backlog is in the old format is converted the first time a flow command writes to it, with a backup, losing no item, link, text or history, and without stopping the run. What the conversion could not classify is marked unsorted, and a triage sorts it.

## Background

**B-9072be93.** User request, 2026-12-15. Measured over the 9 flows with 4 or more milestones (apply and settle milestones not counted): none has a code or perf review recorded in its store before at least 3 milestones had launched, 5 had their first after every milestone, and 3 have none recorded, one of those with 8 milestones launched. Users already improvise the pass by hand: one flow added a milestone to close its high-value and trivial backlog rows, another added two to close rows tagged during the run. Wanted: at a milestone boundary, judged on what the run produced, offer one pass that reviews the milestones since the last review, pulls in open backlog rows on the same ground, applies the picks, then re-reads the brief against what was built and proposes keep, reshape, drop, move to backlog or add for each remaining milestone. The natural place is before a deferred milestone is elaborated, where the run already stops. Pieces that exist: the review-engine, the apply-engine, plan --add-milestone and --elaborate, plan drift.

Decided by the user, 2026-12-15: the checkpoint is offered, never run by itself. Offer it particularly where the work finished so far is the base later work builds on, where the implementation has not gone smoothly, or where it raised significant tangential findings or open questions.

Evidence: `notes/backlog-B-9072be93.md`

**B-53e11e88.** compute() takes base as the first parent of the oldest stamp and has no notion of an earlier finished run. A mid-flow checkpoint review needs the bounds to start after the last finished code or perf run of the flow, or to take a milestone list. Until then pass --base, --head and an explicit scope by hand.

Evidence: `notes/backlog-B-53e11e88.md`

**B-1e7c550b.** Step 2, Unfinished plan work, offers 'run the plan's unfinished work first' as the recommended option and orders the fix milestone after every unfinished one. When the review was a checkpoint, the fixes should land before later milestones build on the code. Workaround: pick 'let the fixes run as soon as they can'. The question was added to settle B-3f45d7d9, where the unfinished work ran unasked; the question is right, its recommended order is what a checkpoint changes.

Evidence: `notes/backlog-B-1e7c550b.md`

**B-cf1dc930.** User request, 2026-12-15. write-and-prove.md says how many milestones to cut and when to defer, never whether the work belongs in the flow; nothing ties a milestone to a success criterion, and the approval gate lists deferred milestones only under For the record. Wanted: a goal sharp enough to refuse work, each milestone naming the success criterion it serves, work that serves none offered as a backlog direction instead, and deferred milestones shown at approval as a choice. The aim is focus, not a smaller or shorter flow: a deferred milestone that serves the goal stays.

Evidence: `notes/backlog-B-cf1dc930.md`

**B-cf21b41d.** User request, 2026-12-15. summary, kind and area are frozen because the id hashes them, so a correction means capturing a successor and superseding. Everything a row knows sits in one context string. kind mixes what a thing is (bug, debt) with what it needs (question, direction). tier and focus exist but are almost unused: across 7 repos, 4 of 274 open rows carry a tier and none is queued. Wanted: editable fields with the id fixed at mint, structured detail such as problem, proposal, value and what would settle it, a clearer classification, and a direction row that can be posed to the user and taken, parked or rejected in one pick with the reason kept so it is not proposed again. Includes the glimpse editing surface.

Decided by the user, 2026-12-15: classify what an item is (defect, debt, direction, question) separately from what it needs next (ready, needs a decision, needs investigation). The backlog skills carry a step that migrates a repo's items when asked to triage or evaluate its backlog; a cleanup round over each repo follows this work.

Evidence: `notes/backlog-B-cf21b41d.md`

**B-f2991115.** Across 7 repos and 2757 stored rows, 25 have a seen_count above 1, all in one repo; dev-tools has 0 of 852. backlog-capture calls a rising seen_count the store's own signal that an item deserves promoting, so that signal is effectively absent. A likely-duplicate or related verdict should be able to record another sighting on the existing row, with its own note, instead of minting beside it.

Evidence: `notes/backlog-B-f2991115.md`

**B-962b4dc8.** User request, 2026-12-15. Plan Open reads only the ids passed with --from, and a milestone close reconciles only rows a task already closes. In dev-tools 6 of 53 open rows name an area no longer in the tree, and B-d05d1f05 asks for a self-edit rule that implement-engine now has as rule 9. /backlog forbids applying any disposition the user did not give. Wanted: at plan open, milestone close, checkpoint and flow close, look up open rows on the touched paths; pull in the ones the work covers, close with cited evidence the ones the code has already settled, and offer the rest. Needs a rule for what an agent may close unasked: proven fixed or subject gone yes, a judgement of value no.

Decided by the user, 2026-12-15: old open items are considered for appropriate treatment during planning. New items raised by a run are channelled into an automatic cleanup round, or raised for the user's decision with the options to address them there and then with the direction discussed, or to defer them to a later milestone or a later flow.

Evidence: `notes/backlog-B-962b4dc8.md`

## Unknowns

- store-change: settled, notes/store-change.md.
- repeat-matching: settled, notes/repeat-matching.md.
- classification: settled, notes/classification.md.
- checkpoint-fit: settled, notes/checkpoint-fit.md.
- scope-test: settled, notes/scope-test.md.
