# v2-visual-loop

> Closed on 2026-12-23 without a plan. `docs/flows/ui-design-path/brief.md` replaces it and covers every
> subject below; this brief stays as the record of the post-mortem's options.

> Draft opened 2026-12-06 to hold this plan's context. No interview has been held: the Intent below is
> the user's request and the backlog rows only, and the Success criteria are a proposal to confirm in
> the interview before anything else is written. Plan 2 of three; see Background.

## Intent

- The user, 2026-12-06, on the private project's run: "weak and stumbling ui-capture and evaluation". Then: plan
  "optimal fixes and improvements or overhauls".
- B-1d8b0259: visual inspectors are given only opaque state names, so they open the project's capture script and capture declaration, which name each control's planted defect, and the controls are no longer judged blind
- B-7106068f: render.sh cannot render a state narrower than 500 px: the geometry probe never reaches the asked viewport

## Non-goals

Proposed, to confirm in the interview:

- Gate command lists, worker test and format checks, the base tree, and the refused write to
  `.claude/ui-capture.toml` (B-44dc96b7): plan 1, `v2-verify-early`.
- Backlog folding, shared seams, consolidation rows and review per milestone: plan 3,
  `v2-carry-forward`. Routing an accepted visual round to a later milestone is plan 3's too.
- Pixel baselines against the chosen mock. The earlier `v2-ui-fidelity` flow ruled them out, and the
  mocks in this run were wrong or silent six times, so a diff would have failed correct builds.

## Scope budget

Not set. Agree it in the interview.

## Success criteria

Proposed, not yet agreed with the user:

1. A UI milestone whose screens are right passes the visual pass, and "accept the look as it is" is a
   rare exit, not the normal one.
2. The agent that builds a screen sees it, and its measurable defects, before the milestone gate.
3. An unchanged capture keeps its verdict from one round to the next.
4. Alignment, overlap, overflow and clipping are measured by a script, the same way every time, and an
   inspector judges only what a script cannot.
5. A capture's framing is stated and checked, so no fix task repairs only the capture script.
6. An inspector has what it needs to judge a state without opening the project's capture source, and a
   control it meets is blind.

## Background

Plan 2 of three from the post-mortem of one flow of a private project
(2026-12-05 and 12-06, run on dev-tools `923b8f4a`). The findings for all three plans are in
`docs/flows/v2-verify-early/notes/postmortem-digest.md`, section 3 for this plan (U1 to U7). The full
evidence is the raw report `02-ui.md`, kept on the authoring machine only in the git-ignored
`.implement-v2-runs/postmortem-2026-12/`; read it before Design. The split and its order are the user's
decision of 2026-12-06.

What the run showed (milestones C, D, E and F were UI milestones):

- The capture command never failed: 12 runs, 6 to 17 s, up to 19 states. The evaluation loop never
  converged: 12 of 12 visual runs ended failed, 4 of 4 milestones used all three passes and ended in the
  user's accept, and all 10 accepted states were fixed by hand the same day in about 40 minutes.
- Cost: 30 of 81 tasks were visual fix tasks, 178 minutes of wall time, 15 questions to the user, 4 of
  them arbitrating inspectors over byte-identical images.
- New failures each round came from fix regressions, from fresh inspectors re-judging 49 byte-identical
  captures (5 flipped), and from framing changes (`implement-v2-engine/references/visual.md` lines 33, 55,
  158, 162, 244).
- Framing is unspecified: 7 of 30 fix tasks repaired only the project's capture script, and the
  orchestrator's own fix produced whole-page images twice. The capture check (`visual.md:61-66`) never
  looks at image size; look entries run to 599 characters (`plan-v2-engine/references/ui-layout.md:79-100`).
- Builders never see their screens: `plan-worker-*.md:84` forbids the capture and the pass runs after the
  gate. Round-1 states not passing: 11 of 13 (C) and 5 of 5 (F) with no builder capture, 6 of 13 (D, E)
  where an elaboration improvised one.
- The geometry probe raised 4 entries in 157 captures: 3 sticky-bar false positives
  (`ui-capture` `geometry-probe.js:215`, fixed only in the project's vendored copy) and 1 plant. 13 of 23
  UI fixes were 1 to 16 px alignment steps that all 43 inspectors measured with ad hoc image scripts.
- Mocks are standalone HTML (`ui-layout.md:25`) and were wrong or silent six times. The layout options
  are published as a page by rule (`ui-layout.md:35`), which the user could not open.
- Controls: 21 of 21 caught, never blind (`implement-v2-visual.js:178-194` gives only state names), plants
  of 60 to 92 px against real variance of 1 to 4 px between inspectors.
- Never judged: interaction, widths between the declared viewports, console errors (a ResizeObserver loop
  sat unread in a capture log), a second theme, real data.
- Orchestrator ceremony: one defect per state in the index forces reads of 38 to 56 KB notes; 29 to 43
  `tomlctl` calls per pass; one compaction mid-pass.
- The project's capture script grew from 368 to 2,372 lines in four milestones, two thirds of it a
  hand-written fake backend, edited by 13 tasks. The contract is thin where it is easy and silent where
  it went wrong: framing, state metadata, where plants live, console errors.

Options the investigator ranked, with its recommendation:

- Targeted repairs: carry verdicts across byte-identical captures and treat `unsure` after a pass on
  identical pixels as a disagreement (would have passed milestone D); check image size in the capture
  check and write a framing rule; upstream the sticky-layer fix to the probe; pin the working directory
  of the own-capture means; fail a capture on console or page errors.
- Structural: a builder's capture on every UI row, with state definitions in the row that builds the
  screen; a state manifest (`--list --json`) passed to the inspector, with the capture source off limits;
  measured alignment classes in the probe and an `expect` on look entries; mocks sized to the measured
  content box, with text constraints ranked over the picture; engine-supplied plants or a skill-owned
  calibration set in place of project-built controls; a geometry-only width sweep.
- Overhaul: move the look into the task. Each UI task becomes build, own capture, scripted assertions,
  one inspector over that task's states, fix in the same worker context, all before the gate; the
  milestone pass shrinks to a confirmation sweep over captures changed since their task verdict.
- Recommended order: the first three repairs, then builder capture, manifest and measured alignment
  together (they share the contract revision), with the overhaul as the direction once those hold.
- What held and should stay: the inspector's rubric and located, measured notes; the disagreement rule,
  which found all four fail-after-pass flips; the accept path's backlog rows; capture speed.

Constraints already on record: Playwright MCP is disabled by the user for its process cost, and
`v2-ui-fidelity` decision D38 keeps mocks at 500 px wide or more until B-7106068f is fixed. Any change
to the `ui-capture` contract or the plan schema means project capture scripts and the catalogue gates in
`cli::dispatch::tests` must follow.

**B-1d8b0259.** Seen in a private project's flow (its backlog rows B-e17628cb and B-d5855721): 10 of 43 inspectors opened web/scripts/capture.ts or .claude/ui-capture.toml to learn what a state shows, and so saw the controls list and the CSS planted for each control. All 21 controls were still failed, but the plants were 60 to 92 px where the real defects that round were 1 to 16 px, so the controls proved little. Fix options: give each inspector a state manifest (what the state shows, its route and fixture) so it has no reason to open the script; keep the planted change outside any file the manifest points at; forbid the declaration in the inspector brief; size plants like real defects or drop controls for a cheaper proof.

Evidence: `notes/backlog-B-1d8b0259.md`

**B-7106068f.** Headless Chrome's --dump-dom window never lays out narrower than 500 px, so render.sh's geometry pass widens the window three times, still reads a 500 px viewport, and exits 1 with 'could not size the probe's viewport'. The --screenshot pass does honour the width (a 480x360 PNG comes out 480 wide), so only the geometry key is missing. Measured 2026-11-18: --size 480x360 and 320x360 fail; 500x360 and 600x400 pass. Workaround: render mocks and fixture states at 500 px wide or more (v2-ui-fidelity decision D38). A fix probably lays the probe page out inside a fixed-size iframe, which needs --allow-file-access-from-files for a file:// child. Only mocks and fixtures go through render.sh; a project's own capture command drives its own browser.

Evidence: `notes/backlog-B-7106068f.md`

## Unknowns

Candidates, to be confirmed or settled by reading before Investigate:

- direction: targeted repairs only, the structural set, or the overhaul that moves the look into the task. The user's to choose at Directions.
- worker-capture: can a worker run the project's capture for its own states while siblings run, given the contract's free-port and own `--out` rule, and what does the milestone Workflow need for a per-task inspector loop?
- measured-alignment: which alignment classes can the geometry probe measure reliably (baseline, edge, gap, track width), and how does a look entry state an expectation a script can check?
- state-manifest: what a state manifest must carry for an inspector to judge without the capture source, and where a control's planted change can live out of its sight.
- controls: keep project-built controls, replace them with engine-supplied plants or a calibration set, or drop them.
- mocks: how a layout option can be drawn against the real app's content box, and how the options reach the user without a page they cannot open.
- plan-1-overlap: what `v2-verify-early` landed for worker-run checks and the declaration write, since builder capture stands on both.
