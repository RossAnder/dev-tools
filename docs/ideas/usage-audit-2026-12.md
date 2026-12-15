# v2 usage audit, 2026-12

Sources: 14 dev-tools backlog items opened since 2026-11-18; 46 v2 sessions since 2026-11-20 in
my-advantage-tech (13), advantage-portal-feeds (14), reportdesignkit (10), partnerhub-pages (4) and
strapi-server (5); a read of glimpse; an audit of the four v2 engines' questions and reports; a
survey of Claude Code changes since October 2026. Session ids are prefixes under
`~/.claude/projects/<encoded repo>/`.

## Decisions (user, 2026-12-02)

- Split: the glimpse quick wins (G3 display, G4, G5) land directly; then three `/plan-v2` plans —
  (1) glimpse v2 findings feed + Plan tab, (2) v2 run loop + questions and reports, (3) tomlctl verbs
  and backlog bugs.
- Plan review: at most one re-check of the fixes; anything after it is recorded as waived with a
  default reason and the user just picks Approve.
- This round tries all three: a question-guard mod, a flow pane mod, and a code mode trial.
- Plan tab layout (class `look`): **outline + reader** — a left pane listing the sections with
  counts and warning marks (health, handovers open/total, milestones done/total, then decisions,
  contracts, departures, changes, timeline, cost, brief and notes); the right pane shows the chosen
  section with each record's full text wrapped, nothing truncated, door/provenance as one-character
  marks (`!` one-way, `?` agent-assumed) plus a short label. Chosen over a status board and a
  folded single list, mocked against advantage-portal-feeds `feed-preview-kit`.
- Already stated by the user in sessions, not re-asked: fix rounds rerun only the failed tests.

## 1. Run loop: correctness and cost

| # | Finding | Evidence | Direction |
|---|---|---|---|
| R1 | **A failed gate was recorded as a pass.** `plan run gate --blocks` skipped a block it could not read (`outcome: fail` on its own line); two more runs hit hard parse errors on the same drift. The orchestrator still hand-copies agent output into the blocks file. | rdk `4da939bf` 11-24T13:12, `6dc30061`, `4ab59a33` | Reject unreadable blocks; have `verification` write the blocks file itself. |
| R2 | **Plan-review re-checks never converge.** Each round's hand fixes are the next round's unreviewed delta; 3 rounds of ~20 min / ~20 agents per plan is normal. Every approval forces a typed waiver reason; "use your judgement" does not let the orchestrator waive. | all 4 portal-feeds approvals; mat `9f3a9ab0`, `5cf98534`; rdk `cac63e23`, `75b949fe` | One re-check at most; route fixes through `review apply`; "Approve, waive" option whose label is the default reason. |
| R3 | **Fix rounds rerun the whole 10–15 min gate** against the user's stated rule ("only failed test runs and move on"), twice stated, recurred 12-01. | rdk `0a82a535`, `fbaeb4bd`, `6dc30061` | Fix round reruns failed ids + the fix rows' own checks; full gate once. |
| R4 | **Base rerun is slow and breaks on Windows**: worktree status walked `node_modules` symlinks for 10 min; `git worktree remove` "Filename too long" ×3; CRLF from the worktree checkout made a base test fail. | rdk `0a82a535`, `4ab59a33`, `4da939bf`; strapi `c898c310` | A verb owns base-tree setup/teardown, or skip the base rerun when the failures pass alone (already flaky). |
| R5 | Stopped gate leaves processes and `.rdk/gates.lock` behind (B-37932bb6 recurred). | rdk `0a82a535`, `fbaeb4bd` | Kill the process tree on timeout; release locks. |
| R6 | **Gates ≠ CI**: CI failed on formatting after "all gates passed" (gate ran 2 of 3 `dotnet format` parts). | apf `6c1cb43e` | Design reads `.github/workflows/*` and flags CI steps no gate covers. |
| R7 | `verification` agent on `dotnet test`: ignores `keep_going`, loses failed test names. | apf `3ed80b78`, `f16d1d2e`, `9c354ff1` | Teach `verification.md` the dotnet/vstest output. |
| R8 | **Whole milestone launch lost**: `agent type 'plan-worker-lite' not found`. | mat `e34080d3` | Pre-flight checks worker agent types are loaded; Workflow fails fast. |
| R9 | Repos with `AGENTS.md` get an empty constraints fence; pre-flight greps only `CLAUDE.md`. | mat `fb767774`, `dc747bb8`, `56842c4e` | Fall back to `AGENTS.md` (surveyor, pre-flight). |
| R10 | Commit body claimed rule-removal proofs that run notes say were not done. | apf `9c354ff1`, `08b1b596`, `3ed80b78` | Missing project-required proof becomes a fix task; commit body built from run notes. |
| R11 | Context pressure: 8/14 portal-feeds sessions compacted; an apply run loads ~180K chars of procedure; investigator notes 35–43K read whole. | apf, rdk | Split references by branch; notes lead with a summary; a "next step" printout from tomlctl. |
| R12 | Workers park on trivia (can't write under `.claude/`; parked before the answer arrived); each park costs a relaunch. | rdk `fc6ab3dc` | Orchestrator writes protected files and stamps the row; worker waits for its answer. |
| R13 | ui-capture geometry probe counts rows scrolled out of view; three milestones failed visual round 2 on it. | rdk `0a82a535`, `fc6ab3dc` | Skip boxes clipped by a scrolling ancestor. With B-7106068f (<500 px). |
| R14 | Advisory → finding conversion: refused on 160-char summary cap; verifiers then refuted the fixes the user had just chosen as "deliberate". | mat `fb767774`; apf `06d051ca`, `9c354ff1` | Check the cap at compose; when the user picked the fix, verify the fix, not the intent. |

## 2. Missing verbs and CLI friction

- No verb to reopen a handover; advisory linked as duplicate cannot be resolved; `plan run report` appends instead of replacing; orchestrator hand-writes ~60 audit rows (mat `d6323b9e`, `dc747bb8`, `b775cf44`; apf `08b1b596`).
- `tasks update` refuses a spec carrying its own `probe`; no `--dry-run` (mat `18e0c5dc`, `56842c4e`; apf `6d7c3bcc`).
- Pre-flight hand-loops ~38 `capabilities` checks per session → `capabilities --require <list>`.
- 72 projection misses in 16 rdk sessions; top: `--select … detail` needs `--with body`. Auto-include a named field's section; accept header fields without `--header`. Skill's own `--omit body` example fails (`claude/skills/tomlctl/SKILL.md:135`).
- Review scope default missed the latest commit; run restarted (mat `dc747bb8`).
- Orchestrator writes throwaway scripts for apply constraints and Workflow return parsing → `review schedule --constraint`; Workflow return always carries `escalations`.
- `/implement-v2` with no slug refuses when exactly one candidate exists (rdk `d5835853`); `--elaborate D` recommended while D's deferral trigger was unmet (mat `d6323b9e`).
- `/apply-v2` needs a pasted 14–17-id list after every review → default to the last triage's picks.
- Flow-store git-tracking asked per plan and repeated in every close → one-time project setup check.
- State lost on `/clear` or scratch wipe (visual-pass answers, gate logs) → record answers when given; gate logs in a durable run dir.

Open backlog bugs: B-2e07a310 (directory entries in `files` own nothing in lane-check/commit-paths), B-b86f492c (lane-check skips `docs/flows/<slug>/`), B-2ec98cd6 (contract/handover upsert has no `--new`), B-3c6324e2 (Linux-only `review_cells` failure), B-7106068f (render.sh < 500 px). Debt: B-f19fe703 (`drain.md` at 596/600 lines — blocks any prose addition), B-06a30af5 (relative transcript paths in `agents.toml`, user-decided 2026-11-20).

## 3. Questions and reports

No shared rule shapes questions or reports; `implement-v2-engine/references/questions.md` covers only the worker-relay case.

**Free text forced into options**: plan-v2 interview (`open-and-challenge.md:36`), read-back corrections (`:40`, `write-and-prove.md:15`), "approve or say what to change" (`approve.md:98`), "start a new plan" (`plan-v2-engine/SKILL.md:101`), "unblock another way" (`finish.md:118`), "adjust" (`compose.md:105`), ">4 options → take text" (`triage-and-close.md:90`). Observed: naming/data questions answered by typing over every option; the plan-housing question asked twice; typed text landing on the wrong question of a multi-question form (rdk `cac63e23`); the waive question whose only usable answer was "Other".

**Choice + required reason**: waive (`approve.md:98`, `gate.md:110–116`), accept-and-commit (`gate.md:170–176`), revise (`plan-flow.md:213`), ceiling (`compose.md:87`), refute (`apply-rows.md:207`). The working pattern is `visual.md:269`: the option label is the default `why`.

**Volume**: 14–27 questions per plan; three separate asks to accept wording on one decision.

**Reports**: `report.md:16–55` opens every run with `needs_human —` even on clean success, lists tasks by number, has no "what was built", mixes informational lines (`needs_person = false`) with actions. Approval gate dumps raw field names and id lists (`approve.md:81–92`) and a v1-carrier warning printed up to three times. Triage opens with run-internal counts (cells, uncovered) and id-only groups. Closes print `review stats` instead of what got fixed. You never used the triage reply grammar; plain language worked.

**Proposed rule** (new orchestrator skill, linked from all four engines):
- Pick among known alternatives → AskUserQuestion, 2–4 options, recommended first, a safe leave-it option. Open-ended → plain chat question, end the turn. No option may need typing to be usable; say "or pick Other and tell me" instead. One open question per call.
- A reason is never a second ask: the picked label is the default, a note overrides it.
- `preview` whenever options differ in content (directions, current vs proposed, a map, a fix).
- Batch wording-only confirmations into one question.
- Reports open with what happened and what you must do ("nothing" or a numbered list), then a fixed per-kind skeleton (built / needs you / decided for you / next). Ids only as trailing references; no store field, verb or tier names in prose; informational lines last under "for the record".

## 4. glimpse

| # | Problem | Cause | Fix | Size |
|---|---|---|---|---|
| G1 | v2 findings missing from Review/Optimise | glimpse reads only the three v1 ledger kinds (`tomlctl/src/ledgers.rs:35-75`, `glimpse/src/runtime.rs:723`); `glimpse-v2-visibility` D13 (agent-assumed) left the v2 store out; empty state points to `/review` | Read-only v2 feed via a tomlctl facade: code→Review, perf→Optimise, plan→Plan-review; kind, severity, lens, verdict, blocked, apply state; v2 status classes | M |
| G2 | Plan tab unreadable | 11 sections always expanded (~190 lines), Health last, door+provenance eat ~23 cols per decision, non-last cells capped at 24 chars, unlabelled numbers, numeric task ids | Foldable sections, Health/Handovers/Milestones first, one-char marks, goal as the flexible cell, labels, task refs | M (layout options first) |
| G3 | Cost "42.5M tokens" | Recorded counts are correct; display sums cache reads (~93%) into one figure; milestone and executor rows double-count the same workers; no model recorded | Show in / out / cache-read separately, subheadings + one total, duration-weighted segments; record `model` for a $ estimate | S + M |
| G4 | Can't copy | `v` (release mouse) and `y` (copy id) exist but hints are truncated; `y` copies only ids; herdr captures the mouse | `Y` copies the whole record as plain text; native Windows clipboard with OSC 52 fallback; pinned hints; full-screen text mode | S–M |
| G5 | Backlog search / id lookup | `/` exists but drops closed rows first (641/687 resolved), matches only id/summary/area, one substring, Enter doesn't jump | Search context/tags/kind, AND of words, include closed for id-shaped queries, Enter opens a unique id match | S |

## 5. Claude Code capabilities

- **Code mode** (`CLAUDE_CODE_EXPERIMENTAL_CODE_MODE=1`, v2.1.323+): the model writes JS that makes several tool calls in one step via `REPL`; subagents need `REPL` in `tools:`; Workflow support unconfirmed; experimental. Candidate: the orchestrator's tomlctl-heavy stretches (pre-flight, drain bookkeeping).
- **Mods** (on by default since v2.1.287): in-process plugin hooks with Pane, AgentRow, AskUserQuestion render sites, `tool.call`/`tool.check`, `agent.spawn`. Cannot replace glimpse (session-bound, no draw in `-p`). Candidates: an in-session flow pane via `tomlctl`; a `tool.check` on AskUserQuestion that enforces the question rule.
- Workflow `agent()` model overrides frontmatter — checked: no script under `claude/workflows/` passes `model:`.
- Agent teams (experimental) turns any Claude-named subagent into a teammate — conflicts with the no-`name:` rule if ever enabled.
- Unofficial report: typed free text can be dropped on single-select AskUserQuestion — another reason to ask open questions in chat.
