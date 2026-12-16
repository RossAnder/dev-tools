# accretion-guards

## Intent

Work run through this harness produces fewer diverging implementations and patterns, the kind
that later cost extra effort and risk to maintain and build on. The measure is the user's: over
the next flows of a driven project, fewer findings that two implementations or two patterns of one
thing stand side by side.

To get there, a plan knows which module owns a concern and extends it; tasks working side by side
share one implementation of what they both need; a change that replaces something says what goes;
sibling tasks' work is compared before it is gated; and a review of a flow's work always looks for
copies, the ones the flow itself made included, and can see a test suite that has grown long.

The harness does this with the least machinery that works, and does not itself become a heavy
part to maintain. So the same flow trims the harness's own repeated parts: the root CLAUDE.md's
copies of engine facts, the carriers' hand-kept pre-flight and capability lists, and the helpers
each Workflow script rewrites.

The user also asked, on 2026-12-16, that what a running Workflow and its agents are called be
readable and informative: the stage of the harness run and the task's title, not bare ids.

Items taken in, each written up under Background:

- B-c86fc697: nothing durable records which module owns a concern
- B-12729cf3: no rule says when a task names its precedent, and the canonical example teaches a new file
- B-52c4b519: sibling tasks that need the same capability each write a private copy
- B-f7be56e9: a task cannot state what it retires
- B-054f38be: the duplication lens can be left out of a review without a waiver
- B-bfb33bc4: the duplication lens passes a second copy made by a sibling task of the same flow
- B-9120b043: the test signals cannot see a suite of few long tests
- B-26b4fd10: nothing reconciles sibling tasks' work before a milestone's gate
- B-250eb77e: the root CLAUDE.md restates engine facts the engine skills own
- B-88268b00: carrier pre-flight takes three shapes and repeats its skill-load instructions
- B-f6e21ceb: seven capability lists are kept by hand
- B-d4065deb: the Workflow scripts each rewrite the same helpers
- B-bd42aaea: the implement and apply carriers hold a spliced stop instruction
- B-a6fe67f5: ui-inspector carries no teammate-delivery block

## Non-goals

- A review mode that sweeps a whole subsystem (B-8c7d8ba0).
- A report of a milestone's diff shape (B-f129fae4), a wider cleanup round (B-95808fe7), and a rule
  that accept checks prefer an existing test (B-0662159a).
- Settling whether review keeps its Agent-wave fallback (B-9618a61c), and the fate of
  `implement-lite` and `implement-deep` (B-e66fe656). The user left both in the backlog.
- Report-only checks of the harness's total size or of unreached references (B-ffe1f83d).
- A repeatable procedure that seeds a project's owner record. The record grows from use. The first
  record of the user's main driven project is drafted by hand once this lands, outside this flow.
- Fixing any driven project's code.
- A blocking gate on net lines, new-file counts or textual similarity.
- Changing how any lens other than `duplication` and `test-pruning` is activated, except that
  `intent-fidelity` moves from the review engine's prose instruction onto the same catalogue rule
  as `duplication`, by the user's pick on 2026-12-16.

## Scope budget

No fixed limit, by the user's pick on 2026-12-16: the weight of what this adds to the harness is
judged at plan review and at approval, against the Intent's last paragraph. All work is in
dev-tools: prose and catalogue entries under `claude/`, and `tomlctl` only where a check, a view or
a signal needs it.

## Success criteria

- S1: A project's record of which module owns which concern outlives the flow that wrote it: a
  plan authored later has it in view while its tasks are written, and a worker sees the entries
  that bear on its task.
- S2: When a duplication finding is fixed by settling on one owner, that owner is in the record
  afterwards without anyone adding it by hand.
- S3: Every code task in a new plan names what it extends, or says none was found and how that was
  searched; a plan with a code task that does neither is told so before approval.
- S4: When two or more tasks of one milestone need the same capability, the plan gives it one owner
  the others depend on, and a plan that does not is told so in its review.
- S5: A task that replaces existing behaviour states what it retires, and its milestone does not
  pass while the retired thing is still there.
- S6: A code review bound to a flow runs the duplication lens at standard depth and above, and
  leaving it out takes a recorded waiver.
- S7: Copies a flow itself created are counted together, so a second copy made by a sibling task is
  reported and not passed as a first.
- S8: A project whose test code is long against its production code activates the test-pruning
  lens, however few test declarations it has.
- S9: Before a milestone of more than one task is gated, its tasks' work is compared once for the
  same logic written more than once, and what is found is fixed in that milestone or put to the
  user.
- S10: Each rule, field, check or step this adds has one owning file, and the plan states per
  milestone what it adds to the harness, in parts and in lines, so the weight can be judged at
  approval.
- S11: The root CLAUDE.md states no fact an engine skill or a script owns: its Implement, Review,
  Planning and Apply sections and its setup step table point at the owner, and a session can still
  find from it where each fact lives.
- S12: The carriers share one pre-flight, and a capability an engine needs is named in one place,
  so adding one is one edit and no test exists only to keep two lists in step.
- S13: A helper the Workflow scripts share has one text that a check holds identical across them,
  and the implement Workflow takes which tasks' files overlap from `tomlctl`, not from its own copy
  of the ownership rule.
- S14: The stop instruction in the implement and apply carriers reads as one instruction, and a
  named `ui-inspector` dispatch delivers its report as every other agent's does.
- S15: While a Workflow runs, its opening phase title (its run name under pi), its phases and each agent's label say in plain words what
  is running: the stage of the harness run, and the task's title or the lens's or cell's subject,
  not only an id.

## Background

A survey on 2026-12-16 of this harness and of a Rust and SvelteKit workspace it drives found that
the driven project has a real architecture, drifting at the seams between flows: an older
generation of writers never moved onto the pattern newer entities use, a wizard module that became
the shared domain core, and small helpers copied two to eight times. Review findings there record
consolidations that did not hold. The survey traced the causes to this harness: tasks hold disjoint
files, a worker may not edit outside its own, a task spec rarely names what it extends and cannot
name what it retires, and the duplication lens runs only when a review's budget has room. Old code
left beside new was rare, under 2% of sampled lines, and about half of every added line was test
code.

Checkpoints between milestones, added on 2026-12-15, already let the user have unreviewed work
reviewed during a flow; they run only on the user's yes.

**B-26b4fd10.** Taken in on the user's pick, 2026-12-16.

Problem: The reproduce check is the one vet pass over a worker's return and it looks at one task.
No step compares what sibling tasks wrote. Before checkpoints existed, one flow in a driven project
built ten milestones before its first code review, which then found the same helper written in
four and five modules.

Proposal: After the drain and before the gate, run one finder over the milestone's diff for
duplication against the project's owner record, feeding the existing gate-fix round.

**The trims** (B-250eb77e, B-88268b00, B-f6e21ceb, B-d4065deb, B-bd42aaea, B-a6fe67f5). Taken in on
the user's pick, 2026-12-16; each backlog row holds its detail. `claude/` grew from about 6.3k
lines in September 2026 to 28.6k in December. Seven capability lists are kept by hand and one test
exists to keep two of them in step; pre-flight takes three shapes; the root CLAUDE.md's engine
sections run to about 1,700 words that the engine skills also state, loaded into every session and
14 of the 19 agent types; `caught` is byte-identical in five Workflow scripts and
`implement-milestone.js` carries its own copy of the ownership rule `tomlctl/src/plan/claims.rs`
holds, with no test tying the two.

**Names of running work.** User-stated, 2026-12-16, with no backlog row. Agents in a Workflow are
labelled today by id alone: `task 12 (deep)`, `lens <id>`, `milestone <id>`, `cell <id> <agent>`,
`verify <finding-id>`.

**B-c86fc697.**

Problem: Architecture decisions live in each flow's plan.toml and no plan-engine or implement-engine step reads an earlier flow's. In a Rust and SvelteKit workspace driven by this harness, review findings record a date-parsing helper consolidated by one review and re-duplicated to a fourth copy by a later flow, and a currency formatter consolidated and then grown back to three copies. The only durable owner lines are hand-kept sentences in crate CLAUDE.md files.

Proposal: Keep one per-project owner record, concern to owning module, the way docs/references/ already holds settled outside values. The plan engine reads it in Write, the worker view inlines the lines that touch a task's files as it inlines design, and applying a duplication finding appends the owner it settled on. Decide the file, its format and who may write it during planning.

Value: Targets re-duplication directly, which the survey found is where consolidations are lost. The user picked this on 2026-12-16 as one of the first changes to start on.

Settled by: A later flow in a driven project extends a recorded owner instead of adding a private copy, and its duplication findings name fewer second and third copies.

Evidence: `notes/backlog-B-c86fc697.md`

**B-12729cf3.**

Problem: The precedent field exists and the worker view prints it, but the spec rules never say when to fill it. In a driven project's five flows it is non-empty on 29 of 174 task rows that carry it, and four of the five flows leave it almost entirely empty. The canonical example's first accept check is 'the retry guard lives in its own module', proved with test -f on a new file, which teaches a new file as the unit of work.

Proposal: Add a spec rule: every code task names the helper or module it extends, or says none found with the search that was run. Add a plan check warning for a code row with neither. Replace the example's own-module accept check with one that drives behaviour through the precedent it extends.

Value: Makes reuse a planning question, asked once per task where the whole codebase is in view, not a worker's guess from inside its own files. The user picked this on 2026-12-16 as one of the first changes to start on.

Settled by: The share of code tasks carrying a real precedent in the next flows, and whether the cold reader catches a precedent written only to fill the field.

Evidence: `notes/backlog-B-12729cf3.md`

**B-52c4b519.**

Problem: Tasks in a milestone hold disjoint files and a worker may not edit outside its own, so a helper two siblings both need is written twice or more. Review findings in a driven project name the result: five modules each defining the same private today() function, a required-text rule hand-written in each of four new writers, five term-lookup helpers across four writers. The contract record is the only cross-task mechanism and that project's plans hold none.

Proposal: Add a Write rule and a plan-executor lens probe: when two or more tasks in a milestone need the same capability, a predecessor task builds it in a named owner and the others take it through needs.

Value: Removes the commonest source of same-flow duplication at the point where the plan can still see all the siblings. The user picked this on 2026-12-16 as one of the first changes to start on.

Settled by: Duplication findings of the form 'written in each of the N new modules' stop appearing in reviews of flows planned under the rule.

Evidence: `notes/backlog-B-52c4b519.md`

**B-f7be56e9.**

Problem: In a driven project's five flows, task file notes are marked (new) 337 times and (delete) 10 times, and about 8 of 320 tasks have a removal as their outcome. Deletions there came from the owner's own decisions or from review rounds that went looking. The only deletion-aware plan step is the call-site sweep for names a plan renames or removes.

Proposal: Let a task state what it retires, as a spec field or as required (delete) notes, and have Prove check that each retired symbol or file is gone once the milestone is done.

Value: Makes replacing existing behaviour state what goes, so a change is not accepted on presence of the new code alone. The user picked this on 2026-12-16 as one of the first changes to start on.

Settled by: The share of tasks that change existing behaviour and name a retirement, and the count of superseded paths a later review still finds.

Evidence: `notes/backlog-B-f7be56e9.md`

**B-054f38be.**

Problem: An earlier item decided duplication and idioms stay unsignalled candidates until run data says otherwise. The data is now in: duplication declares activation = candidate and no apply_when, the cell picker treats a candidate with zero hits as not accountable, and a run whose budget is tight drops it with no waiver. In a driven project two of four flow reviews recorded no duplication findings, while the two that ran the lens found the same helper written in four and five modules of one flow.

Proposal: Give duplication always_at at the standard depth for a code-family run bound to a flow, as intent-fidelity is added for flows with a plan.

Value: Duplication between parallel tasks is the most repeated finding class where the lens does run, so it should not depend on spare budget. The user picked this on 2026-12-16 as one of the first changes to start on.

Evidence: `notes/backlog-B-054f38be.md`

**B-9120b043.**

Problem: Both signals count markers such as #[test] per 1000 source lines, with thresholds of 40 and 25. A driven Rust project holds about 11 declarations per 1000 lines while its test code outweighs its production code about 1.6 to 1, with tests averaging over 100 lines in some files. The lens has never fired there and no review store holds a test-pruning finding.

Proposal: Add a line-based measure to both signals, test lines against source lines, beside the declaration count, so either can raise the signal.

Value: Tests were about half of every added line in the surveyed project, and the one lens that questions test volume cannot see it. The user picked this on 2026-12-16 as one of the first changes to start on.

Evidence: `notes/backlog-B-9120b043.md`

**B-bfb33bc4.**

Problem: The lens does not flag an abstraction before the rule of three, nor copies outside the scope that the change did not add to. Copies created by parallel tasks of one flow each look like a first or second copy when reviewed a milestone at a time, and a finding anchored outside the scope goes to the backlog.

Proposal: Count copies created anywhere in the same flow toward the rule of three, and say so in the lens's probes.

Value: Closes the gap through which same-flow duplicates reach a fourth or fifth copy before any review names them. The user picked this on 2026-12-16 as one of the first changes to start on.

Evidence: `notes/backlog-B-bfb33bc4.md`

## Unknowns

- owner-record-path: How do settled outside values reach `docs/references/` today (who writes them, which drain step or verb promotes them, who reads them and when), and what is the least change that would let a project's concern-to-owning-module entries reach the plan engine's Write step and a worker's task view by the same kind of path?
- precedent-and-retire: How do a task spec's `precedent` and file notes travel from the plan store to `plan check`, the worker view and Prove, and what would a check for a code task with no precedent, and a task's statement of what it retires, each have to touch (store keys, check classes, views, reference files, dispatch tests), including whether an accept entry with a read-only sweep already expresses that a retired thing is gone?
- duplication-activation: How do `always_at`, the flow-bound additions in the review engine's compose reference and the cell picker decide which lenses run and which omissions need a waiver, what is the least change that makes `duplication` run on every flow-bound code review at standard depth and above, and what base and scope does such a review see, so that copies the same flow created earlier can be counted?
- test-signal-measure: How are the health signals `test-growth` and `test-ratio-high` detected (code path, inputs, cost), what would a measure of test lines against source lines need beside the declaration count, and what do both measures read on this repository today?
- reconcile-step: Between a milestone's drain and its gate, what already runs (the reproduce check, the lane check, the visual pass), through which Workflow and agents, and what is the least machinery by which one finder could compare sibling tasks' work for the same logic written twice and feed the existing gate-fix round: the review store with `review-finder`, the reproduce Workflow, or neither?
- run-labels: Where do a saved Workflow's name, its phase titles and each agent's label, and an Agent dispatch's description, surface to the user (the Claude Code Workflow view, pi, glimpse's agent records), what is on hand at each label site in the six scripts (flow slug, milestone id and title, task title, lens question, cell lens and slice), and what length or format limits apply?
- js-owns-parity: settled, no test ties `implement-milestone.js`'s `owns` to `tomlctl/src/plan/claims.rs`; `claude/workflows/tests/` never names it.
