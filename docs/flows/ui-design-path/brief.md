# ui-design-path

## Intent

- Replace the UI path of the flow harness. Today a layout mock the user picked becomes the thing the build must
  match, which stops the build from improving on it. The user, 2026-12-22: the current path gives rough mocks,
  no regard for the design language, and builders forced to match the mock. Of a page redone by a different
  path, the user said "looks better".
- A UI surface is judged by whether it does its job, speaks the project's design language and keeps a short list
  of must-haves. A builder may improve on everything else.
- A project's design has one known home, and it says how mature and how settled that design is. The user,
  2026-12-23: "the maturity and 'settled' level should shape how the UI work" runs. One of the user's projects
  has "a safe minimal place holder design to use while the functionality is built out"; another is "much more
  fleshed out and settled with some open direction".
- Building that design home is a skill of its own: "code base analysis, extensive discussion, reference images
  and links, colours, fonts, etc."
- It works for web, QML and terminal interfaces alike.
- What would make it a failure although every check passed, in the user's words of 2026-12-23: "too many stops,
  and pages that are correct but dull. Either overusing components where they are not appropriate and new
  components were needed or the opposite where we constantly create new components or reuse the wrong ones for
  established use cases. Focussing too much on actual pixels or accessibility over tokens and feel."
- This flow replaces the draft `v2-visual-loop` and covers every subject of it.

## Non-goals

- Pixel perfection. A small offset is no reason for a fix round, and no fix nudges a value by hand where a token
  or a shared part should carry it.
- Accessibility audits. Accessibility blocks nothing here unless a project writes it into its own design document
  as a rule.
- Any stop for the user beyond the two looks, or a question to them that the design document or the must-haves
  already answer. Which of two sound versions lands is theirs to say, within the finished look.
- Glimpse showing captures, directions or designs. Comparisons are shown in a local HTML page.
- Redesigning `/review`'s visual check. It changes only where the capture contract changes under it.
- Moving a project's existing screens onto a new design once that design settles. This flow keeps screens ready
  for the move and checks that they are; the move is planned as ordinary work when the time comes.
- Pixel baselines or stored golden images, and the Playwright MCP server. Both are earlier rulings that stand.
  Comparing two captures of one run is not a baseline.
- Folding the backlog into elaboration, shared seams, consolidation rows and review per milestone, which are
  `v2-carry-forward`'s.

## Scope budget

- One flow. The measurement fixes come first and are committed on their own, so projects using the capture
  contract today gain from them at once.
- The work lands in this repository. Two private projects each update their own capture command to the new
  contract and then carry a proof, in their own sessions.
- Existing screens are redesigned only where they serve as a proof.

## Success criteria

- S1: a build that departs from the direction the user picked, and keeps every must-have, passes. What the
  builder changed is reported to the user afterwards.
- S2: the must-haves of a surface are few, each a single visible claim, and the user confirmed each one.
  Anything a drafter added beyond them is marked as the drafter's.
- S3: the user looks twice. First at directions made in the project's real interface, already critiqued; then,
  before the commit, at the finished surface beside what it replaces. Both open from a local file.
- S4: a UI milestone ends because nothing blocks. When something still blocks after two critic rounds, the user is
  told what at the finished look and decides there; no round count turns a failure into a pass.
- S5: only three things block a surface: a measured break that a person would notice (something overlapped,
  clipped, overflowing or cut off), a quoted rule of the design language, and a must-have not kept. Every other
  remark is optional and capped, and the builder may decline it with a reason.
- S6: a redesigned surface that is worse than the one it replaces, in any state, does not land unnoticed.
- S7: the agent that builds a surface sees every state of it, and its measured defects, before the milestone's
  gate.
- S8: a state that is cut off, taken at the wrong size, covered by an icon, or that logged an error is reported
  as such, and a bar that is meant to stick is not. No fix round is spent on the capture script alone.
- S9: overlap, clipping, overflow and alignment are measured by a script on web and QML, and column alignment on
  a terminal, so no judge measures pixels. A misalignment is reported as evidence and never blocks by itself.
- S10: an unchanged capture keeps its verdict from one round to the next.
- S11: sizes between the declared ones are looked at, an interaction can be captured as a state, a second theme
  is captured where the project has one, and fixtures are checked against the shapes the real data has.
- S12: a project declares one design document, with a grade of placeholder, forming or settled and a list of
  areas graded differently. Only the user changes a grade.
- S13: the user can start a design session on its own at any time, bring reference images and links, and come out
  with that document, or with a revision of it. A UI plan in a project without one starts by writing it.
- S14: the grade changes how UI work runs. Under a placeholder, directions experiment with layout, looks stay on
  the simple tokens, and the critic asks whether the surface is clear and does its job. Under a settled design,
  directions vary in arrangement only and the document's rules block.
- S15: a screen built under a placeholder can take a new design by changing tokens and shared parts. One that
  carries looks of its own is reported.
- S16: a pattern the design document does not have is named as new at the finished look, and accepting it writes
  it into the document in the commit that lands it.
- S17: projects build no planted-defect screens. The harness owns a small set with faults of realistic size and
  runs it when the judge changes.
- S18: one real UI milestone of a private web project, under a placeholder design, has run on this path and the
  user has judged the result; then one surface of a private QML project, under a settled design.
- S19: a UI milestone that goes well stops the user once after its plan is approved, for the finished look. The
  directions and the must-haves are settled together while planning, and surfaces of one milestone share each stop.
- S20: a surface that is correct but dull is called dull. The critic says whether a surface has the character its
  design document describes and whether it is the best shape for its job, and the builder answers that with a
  bolder revision, not a tidier one, while a round is left. The user sees the critic's word on it at the finished
  look.
- S21: every part of a surface is the right part for its use. The design document says which component serves
  which established use; the plan says for each part whether it is reused, extended or new, and why; and the
  critic reports a component forced where a new one was needed, a new one where an established one serves, and
  one used for the wrong job.
- S22: builders and critics speak in tokens, components and feel. A fix names the token or the shared part it
  changes.

## Background

The evidence is a trial of 2026-12-22 on one page of a private project, and a post-mortem of 2026-12-06. Both
are machine-local: `.implement-runs/ui-path-trial-2026-12/learnings.md`, with `evidence/` beside it, and
`.implement-runs/postmortem-2026-12/02-ui.md`. The learnings file maps every subject of the old draft to a
milestone, with its state in the code on 2026-12-22.

What the trial did: read sibling screens, the design document and the recorded decisions; wrote a one-page
surface brief; built two directions in the real page in a throwaway worktree; had a fresh critic rank them
against the current page, unlabelled, with no mock and no source; merged the best of the three; swept the widths
between the declared ones; and went back to the same critic once.

What it found about today's harness:

- `claude/agents/ui-inspector.md`, pass 4, makes any arrangement that differs from the mock a defect, and the
  inspector is never given the design document.
- `claude/skills/plan-engine/references/ui-layout.md` asks for standalone HTML mocks, records the pick and the
  drafter's own additions as one decision, and publishes the options as a page the user's rules forbid.
- `claude/agents/plan-worker-deep.md` and `plan-worker-lite.md` let only a fix task the visual pass minted run a
  capture, so a builder does not see its own screen.
- `claude/skills/implement-engine/references/visual.md` judges every state again each round, ends after three
  passes, and then asks the user to accept what still fails.
- `claude/skills/ui-capture/scripts/geometry-probe.js` never checks an inline SVG for overlap, because its tag
  names are compared in upper case, and never compares an empty element drawn by its background. It counts a
  sticky bar as an overlap. Each project copies the probe, and the copies have drifted.
- The capture check looks for files and keys, never at the size of an image or whether the page fitted.

What the post-mortem found, over four UI milestones: 12 of 12 visual runs failed, 4 of 4 ended in the user's
accept, 5 of 49 unchanged captures got a different verdict, 7 of 30 fix tasks repaired only the capture script,
and 13 of 23 real fixes were alignment steps of 1 to 16 px that no script measured.

Interview answers of 2026-12-23 that later steps rest on:

- Freedom: anything outside the must-haves. Looks: at the directions and at the finished result. Critic: two
  rounds, then ask. Planted defects: owned by the harness.
- The design-language skill is a milestone of this flow and also runs alone.
- A grade covers the project, with named exceptions.
- Placeholder: "light, clear, functional. focus on layout experimentation keeping the simple tokens for looks.
  ui should be in a state where it is easy to migrate to a new design once the time comes".
- Settled: a pattern the document lacks may be built, and is shown as new at the finished look.
- Stacks: all three. Proof: the web milestone, then a QML surface.

What the trial does not show: it was one page, already known to be weak; one critic of the builder's model
family; no terminal or QML interface; and no surface built from nothing.

Limits on record: a Workflow has no way to ask the user, a subagent cannot ask either, and the harness never
publishes a page to the web.

## Unknowns

- measurement: settled, D11 and D12. Asked: Which overlap, clipping, overflow, alignment and page-did-not-fit checks can one shared script make on a web page, and which on a QML or Quickshell window, without raising false alarms, and what must a project supply for it?
- directions-in-app: settled, D13, D14 and D15. Asked: How can two or three design directions be built and captured in a project's real interface, web, QML and terminal, without disturbing its working tree, and what does that need from the project?
- builder-loop: settled, D4 and D5, by a live test on 2026-12-23. Asked: How can one builder build a surface, capture it, have a fresh critic judge it and revise it in the same context, up to two rounds and before the milestone gate, given what a Claude Code Workflow script and a plan worker can and cannot do?
- design-document: settled, D9, D10 and D20. Asked: What do existing formats for design documents, component inventories and design tokens offer, and what must ours hold so that a planner, a builder and a critic can each use it, with a grade of placeholder, forming or settled and areas graded differently?
- critic-character: settled, D2, D5, D6 and D18. Asked: How can a model critic tell a correct but dull interface from a good one, and a well-chosen component from a forced or needless one, reliably enough to be worth a revision round?
- plan-records: settled, D7, D8 and D17. Asked: Which plan and task records, checks, verbs, skills and agents name mocks, look entries, capture states, controls or visual rounds today, and what does each have to become for surface briefs, must-haves, a design document with a grade and a critic's verdicts?
