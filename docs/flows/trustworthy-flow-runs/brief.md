# trustworthy-flow-runs

## Intent

A flow run's verdicts can be trusted. When a milestone's gate passes, every check it owed really
ran or was really proved, and a gate that should pass is not sent to fix rounds; when the visual
pass says a UI looks right, its inspectors judged the planted controls blind, against defects
sized like real ones; when parallel workers run, none damages another's work or the machine's
disk; and the records a run leaves in git hold nothing tied to one machine.

The items this flow takes up, by area:

- Visual pass: B-1d8b0259 and B-d267e4fb (inspectors learn which states are planted), plant
  sizing (controls planted at 60 to 92 px against real defects of 1 to 16 px), B-7106068f
  (render.sh cannot render a state narrower than 500 px).
- Workers: B-88ece404 (private build copies collide in the shared scratchpad and fill /tmp);
  the contract forbids build copies outright; B-84a0a535 (agents audit misses a build in a
  heredoc whose shell is named on an earlier line).
- Engine self-edits: B-d05d1f05, now only the open question whether a pending AskUserQuestion
  blocks a worker's SendMessage, settled by a live-session check the user runs, then a
  correction of the engine's questions reference.
- Run records: B-06a30af5, transcript paths in `agents.toml` written relative to the session's
  transcript directory and resolved on read in tomlctl and glimpse, plus a migrate command that
  rewrites an existing repo's stored absolute paths.
- Gate correctness: B-4ddae376 (a proof left not_run under a passing gate lets the round pass),
  B-355b2d50 and B-25aad6c7 (a held command cannot be settled, and re-entry routes it to fix
  rounds), B-61a69b9e (review refuses every handover target), B-6b3c6afc (stale gate_reruns and
  gate_locks), B-9e7154f5, B-5621b3ec, B-f2842d96 (gate list labels and deduplication).
- Gate runners: B-f473ca1c (nextest FLAKY counted as failed), B-32cd80f6 and B-4e3b545e and
  B-be05ca26 (pytest ERROR lines, rootdir, wrapper ids), B-a0974748 and B-1ec37af9 (.NET in a
  wrapper, runner chosen from the environment), B-978be116 and B-23a29303 (MTP behaviour taken
  from one fixture), B-55d0371b, B-6fe29245, B-a2aa09fe, B-0ffbc325, B-2714a6ae (runner module
  debt), B-16ab839b (POSIX reap can signal a recycled session).

## Non-goals

- Rewriting git history: committed `agents.toml` rows keep their old paths in history; the
  migrate command fixes the working tree, and the user runs and commits it in each repo.
- Running the migration or committing in any other repository.
- New gate runners or new languages beyond the adapters that exist (nextest, pytest, dotnet).
- New visual-pass features beyond blindness and plant sizing: no new rubric, lens or capture
  kind.
- Allowing worker build copies under any scheme.
- glimpse features beyond reading the relative transcript path.

## Scope budget

All work in dev-tools: tomlctl, glimpse, the `claude/` agents, skills and Workflow scripts.
About 28 backlog items; several milestones, cut by area. Items that can only be settled by a live
run this machine cannot make (a .NET Microsoft.Testing.Platform project, a live Claude Code
session) become steps for the user rather than guesses.

## Success criteria

- S1: a milestone gate passes only when every accept check it owed either ran and passed or was
  proved by a gate that ran it; a check nobody ran or proved fails the round or is run.
- S2: a command held out of a gate, by the plan or by the orchestrator's judgement, is settled
  the same way, and a session re-entering between the two records is not sent to fix rounds with
  nothing to fix.
- S3: the gate runners report a test as failed exactly when its final result is a failure: a
  nextest test that passed on retry is not failed, a pytest test that errored in setup is, and
  pytest and .NET ids line up with what the rerun and the proofs match, inside a wrapper too.
- S4: gate bookkeeping does no wasted or wrong work: no duplicate base or rerun commands, no
  stale rerun or lock metadata for a removed gate, labels naming the entry a row came from, and
  a reap never signals a session the gate did not start. The stale-metadata clause was met before planning: b123417c prunes them in patch_milestone and B-6b3c6afc is resolved; no task serves it.
- S5: a visual inspector judges each state without being able to learn which ones are planted:
  it gets a manifest of what each state shows, is barred from the capture script, the capture
  declaration and earlier rounds' notes, and its note never names a planted state.
- S6: a planted control's defect is sized like a real defect, so a failed control shows the
  inspector would catch the defects that matter.
- S7: render.sh renders and measures a state at any width down to at least 320 px. Met before
  planning: dbc1207d already did it, rechecked 2026-12-16, and B-7106068f is resolved; no
  milestone serves it.
- S8: parallel plan workers never copy the tree to build; the worker contract says so and says
  what to do instead when the shared tree does not compile.
- S9: a committed `agents.toml` holds no machine-local path; tomlctl and glimpse still open
  each transcript, and one command converts an existing repo's rows.
- S10: the engine's questions reference states, from a live check, whether a pending question
  to the user blocks a worker's message to the orchestrator.

## Background

**B-1d8b0259.**

Problem: Seen in a private project's flow (its backlog rows B-e17628cb and B-d5855721): 10 of 43 inspectors opened web/scripts/capture.ts or .claude/ui-capture.toml to learn what a state shows, and so saw the controls list and the CSS planted for each control. All 21 controls were still failed, but the plants were 60 to 92 px where the real defects that round were 1 to 16 px, so the controls proved little. Fix options: give each inspector a state manifest (what the state shows, its route and fixture) so it has no reason to open the script; keep the planted change outside any file the manifest points at; forbid the declaration in the inspector brief; size plants like real defects or drop controls for a cheaper proof.

Evidence: `notes/backlog-B-1d8b0259.md`

**B-d267e4fb.**

Problem: Seen over three visual rounds of one UI milestone in a Rust and Svelte repo: inspectors opened the project's capture script to check its fixtures, where a comment named the planted state, and round 2 and 3 inspectors read the earlier rounds' notes, whose coverage lines name it too. Every control was still failed on what the picture showed, but a control only proves an inspector that is blind to it. Options: forbid reading the capture script and earlier notes in the agent file, and forbid an inspector's note from saying which state is planted.

Evidence: `notes/backlog-B-d267e4fb.md`

**B-88ece404.**

Problem: Seen 2026-12-06 on v2-verify-early milestone A: while the shared tree did not compile, several workers copied the crate into the session scratchpad to run their narrow tests; two used the same directory name and one deleted the other's target dir, and a 3 GB target hit the /tmp quota. Others built under the user cache directory instead and left those directories behind. A worker making an isolated build copy needs a unique directory and must remove it; better, the worker contract should say whether such copies are allowed at all.

Evidence: `notes/backlog-B-88ece404.md`

**B-d05d1f05.**

Problem: The rule exists: implement-v2-engine SKILL.md rule 9 (Self-edits) and run-milestone.md "Snapshot a self-edited engine" snapshot every engine's references/ and v2-dialogue before a launch that edits them; v2-run-loop milestone C ran under it. Question (1) is settled: a probe on 2026-12-03 (Claude Code 2.1.335) found that an edited junction-linked SKILL.md does not reach a running session, so the snapshot needs no SKILL.md. Still open: (2) whether a pending AskUserQuestion blocks a worker's SendMessage reaching the orchestrator; questions.md marks it unverified. One live-session probe settles it; then correct questions.md and resolve this row.

Evidence: `notes/backlog-B-d05d1f05.md`

**B-06a30af5.**

Problem: Flow stores were un-ignored on purpose 2026-11-12. The stale 'git-ignored' paragraph of references/agents.md is fixed, and since b5d33317 the flow-store commit always stages agents.toml through plan emit commit-paths --for flow, so inclusion is consistent. Still open: rows hold absolute machine-local transcript paths (36 tracked files in the public reportdesignkit). Decided by the user 2026-11-20: keep the store tracked and write transcript_path relative to the session's project transcript directory (<session>/subagents/agent-<id>.jsonl), resolving it against the config dir's projects/<encoded repo path>/ on read in tomlctl agents (record.rs) and glimpse (app.rs). Needs its own plan: tomlctl and glimpse code, a schema note and a reinstall of both; already-committed history keeps the old paths.

Evidence: `notes/backlog-B-06a30af5.md`

**B-7106068f.**

Problem: Headless Chrome's --dump-dom window never lays out narrower than 500 px, so render.sh's geometry pass widens the window three times, still reads a 500 px viewport, and exits 1 with 'could not size the probe's viewport'. The --screenshot pass does honour the width (a 480x360 PNG comes out 480 wide), so only the geometry key is missing. Measured 2026-11-18: --size 480x360 and 320x360 fail; 500x360 and 600x400 pass. Workaround: render mocks and fixture states at 500 px wide or more (v2-ui-fidelity decision D38). A fix probably lays the probe page out inside a fixed-size iframe, which needs --allow-file-access-from-files for a file:// child. Only mocks and fixtures go through render.sh; a project's own capture command drives its own browser.

Evidence: `notes/backlog-B-7106068f.md`

**The gate items.** B-4ddae376, B-355b2d50, B-25aad6c7, B-61a69b9e, B-6b3c6afc, B-9e7154f5,
B-5621b3ec, B-f2842d96, B-f473ca1c, B-32cd80f6, B-4e3b545e, B-be05ca26, B-a0974748, B-1ec37af9,
B-978be116, B-23a29303, B-55d0371b, B-6fe29245, B-a2aa09fe, B-0ffbc325, B-2714a6ae and
B-16ab839b were taken in after the interview; each one's problem and proposal is its backlog row
(`tomlctl backlog get <id>`). On this machine `dotnet` is installed but does not start (no
`libhostfxr.so`), `pytest` and Playwright's Chromium are available.

**Decisions from the interview.** The blind-inspector fix is a state manifest plus read bans,
with plant sizing added; worker build copies are forbidden, not isolated; the agents.toml change
is the relative-path design the user chose on 2026-11-20 plus a migrate command; the self-edit
question stays as a step the user runs.

## Unknowns

- gate-owed: how do the gate list, `evaluate_proofs`, `judge`, `round_outcome` (tomlctl/src/plan/gate/list.rs, record.rs) and `plan next` treat a proof left not_run under a covering gate that passed, and a command held out of a gate (plan-marked external, or held with `--hold`) through `plan run gate`, `--rerun` and `--accept`; what is the smallest change that makes an unproved check fail the round or run, and one rule that settles both kinds of held command without sending a re-entry to fix rounds (B-4ddae376, B-355b2d50, B-25aad6c7)?
- handover-review: what would routing `RecordKind::Handover` through `upsert_handover` in review's record_edit, tier and apply paths involve, and what does a plan review currently do with a handover finding (B-61a69b9e)?
- runner-ids: in tomlctl/src/gate/runner/ (nextest, python, dotnet adapters) and the proof evaluation, what changes give FLAKY, pytest ERROR, pytest rootdir-relative ids, JUnit-mapped pytest ids and .NET ids inside a wrapper, and environment-selected DOTNET_TEST_RUNNER their correct treatment; which of B-978be116 and B-23a29303 can be settled without a live MTP run?
- visual-blindness: what does claude/workflows/implement-visual.js and claude/agents/ui-inspector.md give an inspector today, where would a per-state manifest come from (the milestone's ui_states, the capture declaration), where are controls and their planted defects declared, and how can the harness require plants sized like real defects (B-1d8b0259, B-d267e4fb)?
- render-narrow: can render.sh's geometry probe measure a state below 500 px with Playwright's Chromium, through a fixed-size iframe or another means, and what flags does that need (B-7106068f)?
- transcript-paths: where do `tomlctl agents record` and the glimpse hook write `transcript_path` and where do tomlctl and glimpse read it, how is the config dir's `projects/<encoded repo path>/` derived, and what should a migrate command look like beside `cargo xtask migrate` (B-06a30af5)?
