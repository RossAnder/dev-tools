# Post-mortem digest: a v2 flow run in a private project, 2026-12-05 and 2026-12-06

Source: seven investigator reports over one flow (milestones A to F)
in the private project: its session transcripts, run notes, gate logs, stores and git history. The
run used dev-tools at `923b8f4a`, so every finding below holds at that commit. The raw reports are
kept on the authoring machine only, in the git-ignored `.implement-v2-runs/postmortem-2026-12/`
(`01-gates.md` to `07-workers-review.md`); each finding names the report that holds its evidence.

Decision (user, 2026-12-06): three plans, in this order. Plan 1 `v2-verify-early` (this flow): workers
verify their own work, lean gates, the base tree and the refused write. Plan 2 `v2-visual-loop`: the
visual loop. Plan 3 `v2-carry-forward`: backlog, run record and built code read at elaboration, shared
seams, consolidation tasks, review per milestone. Plans 2 and 3 are opened as drafts whose briefs carry
their findings and the investigators' options. The `Plan` column says where each finding goes.

## The run in numbers

- 43 planned tasks and 38 minted at run time (30 visual fixes, 7 gate fixes, 1 replan); 84 worker
  dispatches: 81 done, 2 parked, 1 failed.
- All six first gate rounds failed; none needed a second fix round.
- All 12 visual runs ended failed; all four UI milestones were accepted by the user at round 3.
- Planning took 292 minutes (46 questions to the user); running took 612 minutes without the night.
- After milestone F: a hand-run backlog sweep of 23 fix commits, then a closing review with 148
  findings before triage (43 confirmed defects, 88 cleanups).

## 1. Gates and verification

| # | Finding | Report | Plan |
|---|---|---|---|
| G1 | Workers may not run a check marked for the gate, so the tests a worker writes first run at the gate. D, E and F failed on exactly the tests their workers recorded as not run; five of six first-round failures were worker-catchable. | 01, 07 | 1 |
| G2 | Accept checks are gate-owned by default and `covered_by` is opt-in and unchecked: 0 of 299 checks used it. 163 of 164 accept commands repeat a whole-suite gate in the same list; 426 of 535 launched commands (80%) were redundant. | 01 | 1 |
| G3 | The commands are cheap (warm nextest 5 s, vitest 13 s); the per-command loop of the `verification` agent costs 4 to 6 s each. About 20 minutes of commands took 88 minutes of agent time. The agent also duplicated one block, skipped four commands and echoes its blocks file back. | 01, 05 | 1 |
| G4 | Marking a check covered drops the proof that the named test exists and ran. | 01 | 1 |
| G5 | Suite gates ran fail-fast: B needed three nextest runs to show three failures. | 01 | 1 |
| G6 | `gate base add --link` is refused over a folder the checkout already holds; nothing checks a base declaration at plan time; the base tree sits on tmpfs and hit the quota; test databases were left behind. (B-17e650ab) | 01, 05 | 1 |
| G7 | Format and lint slips in one file cost whole fix rounds in A and C; the worker view carries no per-file form of those gates. Nineteen task rows told workers to run commands the worker contract forbids. | 01, 06 | 1 |
| G8 | The `\| grep -Eq 'Tests +N passed'` idiom leaves an empty log and no failure detail. | 01 | 1 |
| G9 | The closing gate after web-only fixes reruns the Rust commands; gates carry no roots. | 01 | 1 |

## 2. Workers

| # | Finding | Report | Plan |
|---|---|---|---|
| W1 | The lane check refuses any write target with a `.sha256` sidecar, while the layout step and the request rules give a worker the `.claude/ui-capture.toml` controls write. Two parks; milestone D stalled about six hours overnight. (B-44dc96b7) | 02, 05, 07 | 1 |
| W2 | A worker view is 78 to 83 KB, 70 to 85% of it decisions bound through hub files and not to the task. 31 of 84 views passed the output cap and 23 workers then skipped the decision bodies. | 06, 07 | 1 |
| W3 | Nine dispatches rewrote tracked files with `sed -i`, heredocs or scripts, and four ran the formatter in write mode over the crate; one caused gate A's failure. | 07 | 1 |
| W4 | The pool ran at 1.2 times parallel; milestone B's 11 tasks ran one at a time for 73 minutes because rows chain through shared files. | 05, 07 | 3 |
| W5 | Milestone D's three 20-file tasks hold 16 of the 43 confirmed review defects. No size bound, no self-review step. | 07 | 3 |
| W6 | 181 deviations in 60 of 81 notes, 77 with no means; nothing downstream reads them. The `siblings:` line lists pending rows as if they were running. | 07 | 3 |

## 3. The visual loop

| # | Finding | Report | Plan |
|---|---|---|---|
| U1 | The pass never converges: fix regressions, fresh inspectors re-judging 49 byte-identical captures (5 flipped), and framing churn. The round cap turns into "accept", and all 10 accepted states were fixed by hand the same day. | 02 | 2 |
| U2 | Builders never see their screens: the worker rule forbids a capture and the pass runs after the gate. First-round failures were 11 of 13 and 5 of 5 without a builder capture, 6 of 13 with one. | 02 | 2 |
| U3 | Capture framing is unspecified: 7 of 30 fix tasks repaired only the capture script, and whole-page images came back twice. | 02 | 2 |
| U4 | The geometry probe raised 4 entries in 157 captures, 3 of them false. Thirteen of 23 real fixes were 1 to 16 px alignment steps that each inspector measured with its own script. | 02 | 2 |
| U5 | Controls gave no signal: 21 of 21 caught, plants of 60 to 92 px against real defects of 1 to 16 px, and 10 of 43 inspectors opened the script that names the plants. (B-1d8b0259) | 02 | 2 |
| U6 | Standalone layout mocks were wrong or silent six times, and the layout options are published as a page the user could not open. | 02, 06 | 2 |
| U7 | Never judged: interaction, widths between viewports, console errors, a second theme, real data. | 02 | 2 |

## 4. Carry-forward, backlog and shape

| # | Finding | Report | Plan |
|---|---|---|---|
| C1 | No planning or run step reads the open backlog: 44 rows minted, 13, 6 and 18 of them relevant at the D, E and F elaborations, none read. Later milestones repeated recorded mistakes. | 03 | 3 |
| C2 | Elaboration reads only the plan's own records: not run notes, deviations, run-time decisions or the code as built. Elaborated milestones (21 of 43 planned tasks) get no review and no brief amendment. | 04, 06 | 3 |
| C3 | A noticed problem has one exit, the backlog: duplication a worker reported, debt its own task made, and accepted look defects. Seven post-flow commits were consolidations; 6% of added lines are exact clones (Rust tests 10.8%). | 03, 04 | 3 |
| C4 | Shared homes sat in no task's files and a worker may request only a file it must edit, so copying counted as finishing. The plan can say "imitate" but not "use": no seam record, no factoring pass, no check. | 04, 06 | 3 |
| C5 | Files closure is never proved: all 7 scope requests and 10 duplicate-to-stay-in-lane deviations come from it. | 06 | 3 |
| C6 | Fixing backlog rows has no home in the v2 chain: `/backlog` only triages, and the sweep improvised named agents, inline suites and hand-written resolutions. | 03 | 3 |
| C7 | The duplication and architecture lenses run only in a review started by hand, and were not composed by default even there. One closing review over 48,661 lines took 111 agents. | 04, 07 | 3 |
| C8 | `plan drift` counts the flow's own docs: 290 of 298 changed files in F, with false affected decisions. | 06 | 3 |

## 5. Cost and ceremony

| # | Finding | Report | Plan |
|---|---|---|---|
| O1 | Orchestrator context averaged 300k tokens and peaked at 563k; about 287 KB of procedure loads per session; milestones chain in one session; one compaction mid-visual-pass and one between Prove and Review. | 05, 06 | 3 |
| O2 | Each Workflow launch is 6 to 8 hand-copied calls with the args typed three times. | 05 | 1 |
| O3 | Guessing at `--rows`, `--select`, `--template` and `--count-by` caused most erroring `tomlctl` calls in every session. | 05, 06 | 1 |
| O4 | The close report is mostly "allowed" audit lines, and `agents audit` reports each breach twice. | 05, 07 | 1 |
| O5 | Premise probes: 155 greps, none false in about 240 runs. The second plan-review wave: 1.63M tokens for 18 findings whose fixes were then waived. | 06 | 3 |

## What held

The role rules (no inline builds, no orchestrator code edits, no hand-written stores), the two-commit
scheme, the structure challenge (one agent set both one-way doors), the cold reads (32 points, all
applied), file requests (granted in 11 to 30 s), `backlog check` before every mint (no duplicate in 44
rows), and lite workers (13 of 13 done).
