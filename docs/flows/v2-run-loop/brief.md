# v2-run-loop

## Intent

Make a v2 run cheap, truthful and easy to talk to. The cases come from the 2026-12 usage audit (`docs/ideas/v2-usage-audit-2026-12.md`, sections 1–3 and 5); `tomlctl-audit-fixes` already closed R1 and the tomlctl verbs, and this is the second of the three plans the audit's decisions named.

The user chose (2026-12-02 and 2026-12-03):

- **Gates cost what they must and say what happened.** A fix round reruns only the failed tests and the fix rows' own checks, with the full gate once at the end (stated twice by the user in sessions, R3). A failure that passes on the narrow rerun is flaky and needs no base rerun; otherwise a tomlctl verb owns the base tree, so a base rerun no longer walks `node_modules`, fails on long paths or picks up CRLF (R4). A stopped or timed-out gate leaves no processes or locks behind (R5). The `verification` agent reads `dotnet test` output, honours `keep_going` and names the failed tests (R7). A launch whose worker agent types are not loaded fails in pre-flight, not after the Workflow has started (R8). A commit body claims only proofs the run notes record, and a missing project-required proof becomes a fix task (R10). Planning reads the repo's CI workflows and proposes each step no gate covers as a gate, which the user confirms (R6).
- **Plan review converges.** At most one re-check of the fixes; the fixes route through `review apply`; anything left after it is waived with a default reason and the user just picks Approve, whose option label is that reason (R2). An advisory converted to a finding is checked against the summary cap when the conversion is composed, and when the user picked the fix, the verifier verifies the fix, not the intent (R14).
- **One rule for questions and reports.** A new orchestrator skill, linked from all four engines, states section 3's rule as written: a pick among known alternatives is an `AskUserQuestion` of 2–4 options, recommended first, with a safe leave-it option; an open question is plain chat that ends the turn; no option needs typing to be usable; one open question per call; a reason is never a second ask, the picked label is the default and a note overrides it; `preview` whenever options differ in content; wording-only confirmations are batched. Reports open with what happened and what the user must do ("nothing" or a numbered list), then a fixed per-kind skeleton (built / needs you / decided for you / next); ids only as trailing references; no store field, verb or tier names in prose; informational lines last under "for the record". The engines drop their local variants.
- **A question-guard mod, as a trial.** A Claude Code mod whose `tool.check` on `AskUserQuestion` refuses a call that breaks the question rule with a one-line fix so the model re-asks, and logs every violation so the trial can be judged.
- **Less context per run (R11, full).** Engine references split by branch, so a run loads only the branch it takes, with a measured before/after character count per run path; agent notes open with a short summary the engine reads first; a tomlctl "next step" printout so the orchestrator stops re-reading procedure to find its place.
- **The remaining hand-work.** Workers stop parking on trivia: the orchestrator writes protected files and stamps the row, and a worker that asked waits for its answer (R12). Repos with `AGENTS.md` instead of `CLAUDE.md` get their constraints (R9). A Workflow return always carries `escalations`, so no throwaway parser script is written. `/apply-v2` with no ids defaults to the last triage's picks. Whether flow stores are tracked in git is checked once per project, not asked per plan and repeated in every close. Visual-pass answers and gate logs are recorded where `/clear` or a scratch wipe cannot lose them.
- **Self-edits.** A milestone that edits the engine running it has one rule, and this plan's own runs follow it (B-d05d1f05).
- **UI capture.** The geometry probe skips boxes clipped by a scrolling ancestor (R13), `render.sh` renders states narrower than 500 px (B-7106068f), and the visual pass states its round cap one way (B-6024ee29).

## Non-goals

- glimpse: the v2 findings feed, the Plan tab, recording the model and relative transcript paths (B-06a30af5). The third plan.
- The flow pane mod and the code mode trial; only the question-guard mod is in this plan.
- Anything `tomlctl-audit-fixes` shipped, beyond what a listed case needs from it.
- A project's own capture command; only the ui-capture skill's scripts and rubric.
- Rewording the engines beyond what the question/report rule, the branch split and the listed cases need.

## Scope budget

The four engine skills and their references (`implement-v2-engine`, `plan-v2-engine`, `review-v2-engine`, `apply-v2-engine`) and their carriers; one new orchestrator skill for questions and reports; the `verification`, `plan-worker-lite`, `plan-worker-deep`, `review-verifier` and `review-surveyor` agents where a case names them; the Workflow scripts under `claude/workflows/` and their harness tests; tomlctl source, tests, `README.md` and `claude/skills/tomlctl/` references for the new verbs and flags, with one minor version bump reinstalled at the end; the ui-capture skill's scripts and references; one mod, packaged in this repo as a plugin in the dev-tools-local marketplace and installed at user scope with `claude plugin install`; `scripts/link-v2-review.{ps1,sh}`.

## Success criteria

- A failed gate's fix round reruns only the failed tests and the fix rows' own checks; the full gate runs once, at the end of the milestone.
- A gate failure that passes on its narrow rerun is reported as flaky with no base rerun; a base rerun that does run finishes on Windows in a repo with `node_modules` and long paths, with no CRLF-only failures, and leaves no worktree behind.
- After a gate is stopped or times out, no process it started is still running and no lock it took is still held.
- On a `dotnet test` gate the `verification` agent reports every failed test by name and keeps going when told to.
- A milestone whose worker agents are not loaded is refused before any Workflow launches, naming the missing agent.
- A milestone commit body states no proof its run notes do not record.
- A plan for a repo with CI workflows shows the user each CI step no gate covers, proposed as a gate.
- Plan review runs the fix re-check at most once, and approving with waivers is one pick whose label is the reason.
- Converting an advisory never fails on the summary cap after the user picked it, and a fix the user chose is verified as a fix.
- Every question the four engines ask and every report they print follows the new skill; the mod refuses a question that breaks the rule, and its log says how often that happened.
- Each engine run path loads measurably less procedure than before, with the counts recorded.
- A worker never parks on a write the orchestrator can make for it, and never parks before its answer arrives.
- A repo with only `AGENTS.md` gets its constraints fenced; `/apply-v2` with no ids applies the last triage's picks; the flow-store tracking question is asked once per project; visual answers and gate logs survive `/clear`.
- A milestone that edits the engine running it runs to the end on the engine it started with.
- `render.sh` produces a geometry report at 320 px and 480 px wide, and a box scrolled out of view inside a scrolling ancestor is not counted as a defect.
- A project-required check that a row's attempt records as not run becomes a fix task before the gate.
- Every Workflow return carries `escalations`, so no parser script is written to read one.
- Agent notes open with a summary the engine reads first, and `tomlctl plan next` names the step a run stands at.
- The visual pass states its round cap one way, as a count of fix rounds.
- Handover: the next `/plan-v2` and `/implement-v2` runs in a target repo (reportdesignkit or advantage-portal-feeds) show no full-gate rerun in a fix round, no hand-copied gate blocks, at most one plan re-check, and reports in the new shape.

## Background

The audit read 46 v2 sessions in five repos; each case's session evidence is in its sections 1–3, and the Claude Code mod facts in section 5. Most engine references are 15–33 KB; the implement-v2 engine's `run-milestone.md`, `drain.md`, `apply-rows.md`, `visual.md` and `gate.md` alone are ~134 KB, and an apply run loads ~180K characters of procedure.

**B-7106068f.** Headless Chrome's --dump-dom window never lays out narrower than 500 px, so render.sh's geometry pass widens the window three times, still reads a 500 px viewport, and exits 1 with 'could not size the probe's viewport'. The --screenshot pass does honour the width (a 480x360 PNG comes out 480 wide), so only the geometry key is missing. Measured 2026-11-18: --size 480x360 and 320x360 fail; 500x360 and 600x400 pass. Workaround: render mocks and fixture states at 500 px wide or more (v2-ui-fidelity decision D38). A fix probably lays the probe page out inside a fixed-size iframe, which needs --allow-file-access-from-files for a file:// child. Only mocks and fixtures go through render.sh; a project's own capture command drives its own browser.

Evidence: `notes/backlog-B-7106068f.md`

**B-d05d1f05.** v2-usage-audit-gaps (decision D22) added the rule: Design orders harness edits after the binary-install milestone (write-and-prove.md Self-edits), and the implement engine drains from a scratch snapshot of its references when a launched row edits the engine (run-milestone.md). Probed 2026-12-03 (decision D20): an edited linked SKILL.md does not reach a running session, and a SendMessage sent while an AskUserQuestion is open is queued for the next turn without cancelling the picker.

**B-6024ee29.** visual.md's "two rounds at most" reads two ways: the round is the minted count plus one, so the stop falls on pass three while readers take round 2 as the second pass. State the cap as a count of fix rounds or of passes, not both.

## Unknowns

- gate-loop: How do the implement-v2 gate and its fix rounds run today (`implement-v2-engine/references/gate.md`, `tomlctl plan emit gate-list` and `gate_list_after_round`, `plan run gate`), where does a fix round still rerun the whole gate (R3), how is the base rerun set up and torn down and why does it walk `node_modules`, hit "Filename too long" and pick up CRLF on Windows (R4), what leaves processes and lock files behind when a gate is stopped or times out (R5), and how is the milestone commit body built such that it claimed proofs the run notes say were not done (R10)?
- verification-preflight: How does the `verification` agent parse runner output and honour `keep_going`, what does `dotnet test` / vstest print for failed tests (R7); how could implement-v2's pre-flight confirm the worker agent types are loaded before the milestone Workflow launches (R8); why do workers park on writes under `.claude/` and before an answer arrives, and what would let the orchestrator make the write and the worker wait (R12); and where do pre-flight and the review surveyor read only `CLAUDE.md`, missing `AGENTS.md` (R9)?
- plan-review-loop: How does plan-v2's Review step and `review-v2-engine/references/plan-flow.md` run re-checks today, how are fixes applied between rounds and why are they the next round's unreviewed delta, how does approval force a typed waiver reason (R2); where is an advisory converted to a finding and refused on the 160-character cap, and why do verifiers refute a fix the user picked (R14); and where in plan-v2's Design would reading `.github/workflows/*` and proposing uncovered CI steps as gates fit (R6)?
- questions-reports: Inventory every `AskUserQuestion` site and every user-facing report across the four v2 engines and their references (the section 3 list as a start: free text forced into options, choice plus required reason, the report skeletons in `report.md`, `approve.md`, `triage-and-close.md` and the closes); for each, what the new question/report rule would change, and what the shared skill must state so each engine can drop its local variant.
- context-budget: For each engine run path (plan-v2 authoring, implement-v2 milestone with drain, gate, visual and close, apply-v2, review-v2 code and plan), which references are loaded and how many characters, which sections only one branch needs, and where a split by branch cuts the most; how long are investigator and cold-read notes and how are they read; and what would a tomlctl "next step" printout add beyond `plan stage`'s `next` for implement, apply and review runs (R11)?
- run-handwork: Where does the orchestrator still write a throwaway script to parse a Workflow return and what would an always-present `escalations` field take; how does `/apply-v2` take its ids and what records the last triage's picks; where is flow-store git tracking asked per plan and repeated in each close; where are visual-pass answers and gate logs kept such that `/clear` or a scratch wipe loses them; and what is left of B-d05d1f05 (does an edited linked `SKILL.md` reach a running session, does a pending `AskUserQuestion` block a `SendMessage`)?
- question-mod: How is a Claude Code mod authored, packaged and deployed from this repo (the `plugin-authoring` skill, mods on by default since v2.1.287), what does a `tool.check` hook on `AskUserQuestion` receive and how does it refuse a call with a message the model sees, where can it log violations, and does it run inside subagents and Workflow agents or only the main session?
- ui-probe: How does the ui-capture geometry probe (`claude/skills/ui-capture/scripts/render.sh` and its probe page) decide a box is in view, why does it count rows scrolled out of view inside a scrolling ancestor (R13), what would lay the probe out below 500 px (B-7106068f), and where does `implement-v2-engine/references/visual.md` state its round cap (B-6024ee29)?
