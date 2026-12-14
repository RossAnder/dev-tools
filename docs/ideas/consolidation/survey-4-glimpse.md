# Survey 4: glimpse modernisation onto the v2 flow system

Read-only survey of `glimpse/` at `main` (450c9be0, working tree carries unrelated tomlctl/engine edits), 2026-12-14.
Line counts are `wc -l`. "v1 hits" counted with
`rg -e 'LedgerKind|Kind::(Review|Optimise|PlanReview)|Surface::(Review|Optimise|PlanReview)|RecordEntry|\.record\b|checkpoint|policy|flow_status|plan_path|LedgerRef::(Flow|Scope|File)'`
above each file's `mod tests`.

## Summary

- 68 `.rs` files under `glimpse/src` (about 48,800 lines) + `tests/cli.rs` + 3 fixtures + README/CLAUDE.md/Cargo.toml.
- Verdicts over the 68 source files: **KEEP 34**, **REVISE 34**, **CUT 0**. Outside `src`: REVISE 5 (`Cargo.toml`, `CLAUDE.md`, `README.md`, `tests/cli.rs`, `fixtures/snapshot.json`), KEEP 2 (`build.rs`, `fixtures/backlog.toml`), **CUT 1** (`tests/fixtures/review-ledger.toml`). No source module is v1-only as a whole: the v1 surface is woven through shared modules (the three v1 ledger surfaces Review / Optimise / Plan-review, the execution record, checkpoint verdicts from that record, `[policy]`, `context.toml` status). The CUT work is therefore sub-module: enum variants, transitions, feeds, panels.
- The task graph (DAG, layers, ego, diagram), agents/activity/rollups, backlog triage, Inbox (captures, notes, answers to worker questions), Plan surface, task-spec details, document lane, hooks and herdr wiring are already v2-native or harness-neutral.
- The biggest gap is the review store: glimpse never lists v2 findings (`claude/skills/review-v2-engine/references/triage-and-close.md:202` says so explicitly), so after the cut the three item surfaces it has for reviews would be empty and there is no triage path in glimpse at all.

## What landed already (do not re-plan)

`glimpse-v2-visibility` (approved 2026-11-12, 40/40 tasks `done`, 3 milestones committed at 7bae12e1 / e1379104 / ...; 2 handovers H1/H2 undone, both restart chores): v2 task spec in details (outcome, constraints, means, executor, design/precedent, accept + premises with probe verdicts, file notes, changes, attempts, finding/backlog link, run note); the Plan surface (11 sections: brief, decisions, contracts, handovers, milestones+gates, timeline, notes, changes, departures, cost, health); authored-files feed + document lane (notes, sources at `read_at`, commits, single v2 finding via `tomlctl::review_finding`); links list + back stack; Inbox needs-you (parked tasks, undone handovers, latest report's `needs_person` entries); rollups by milestone and executor; markdown tables.
Usage-audit quick wins G3 (token display), G4 (copy `Y`, Windows clipboard), G5 (search incl. closed, Enter jumps) landed in 641e260d. Gate standing "never show a passing narrow gate as a pass" landed c54e7e27.
**Not landed:** G1 (v2 findings feed), G2 (Plan tab readability: outline + reader layout, chosen as decision class `look` in `docs/ideas/v2-usage-audit-2026-12.md` §Decisions), recording the agent `model` (G3 second half), relative transcript paths (B-06a30af5, open, `tier=deep`). `docs/flows/v2-run-loop/brief.md:20` and `tomlctl-audit-fixes/brief.md:16` both defer "the v2 findings feed, the Plan tab, recording the model, relative transcript paths" to "their own plan", which was never opened.

## Module table

| Path | Lines | Verdict | Reason |
|---|---:|---|---|
| `build.rs` | 14 | KEEP | build metadata only |
| `Cargo.toml` | 46 | REVISE | `description` says "task graph, checkpoints and running agents"; tomlctl path dep stays |
| `CLAUDE.md` | 47 | REVISE | write model names review/optimise/plan-review ledgers, flow-less ledger dirs, `last_updated` freshness gate, `LedgerKind` scope watches; "v2 flow's plan store" |
| `README.md` | 686 | REVISE (heavy) | line 6 "session running `/implement`"; Surfaces §104-181 (four ledger surfaces, `.claude/reviews/<scope>.toml` scopes), Writing §182-225 ledger move table, `--ledger` §79-98, layers "checkpoint row" §289, How it works §622-686 ("execution record remains the durable history" :686); "v2" at 111, 228, 249, 272, 673 |
| `src/main.rs` | 210 | REVISE | `--once --ledger` reads any file as a v1 ledger (`:48`, `:176` `tomlctl::ledger_read`) |
| `src/cli.rs` | 762 | REVISE | HELP `:11` "checkpoints", `:26-27` surface keys review/optimise/plan-review, `:36-38` `--ledger` "review, optimise, plan-review or backlog" |
| `src/config.rs` | 1043 | REVISE (light) | `ItemColumn` (`:239-268`) Category/Effort/Area semantics are v1 finding fields; theme key `checkpoint` (tests `:961`) |
| `src/appearance.rs` | 110 | KEEP | OS light/dark |
| `src/app.rs` | 4679 | REVISE | imports `BacklogFocus, LedgerKind, LedgerRef` (`:14`); `apply_ledger`/scope pick (`app.scope`, `app.ledger_flow`) for v1 ledger-only flows and flow-less ledgers; `changes.record_added` arrival count (`:2249`); stale-agent check on absolute `transcript_path` (`:2296`, B-06a30af5) |
| `src/writes.rs` | 216 | KEEP | write bookkeeping/undo; `LedgerRef` import `:10` narrows with it |
| `src/surface.rs` | 2698 | REVISE | `Surface` enum + `ALL` (`:17-40`) carries Review/Optimise/PlanReview; `ledger_kind`/`of_kind` (`:96-110`); `groups()` per v1 surface (`:113+`); `needs_of` (`:850-910`) is the needs-you builder to extend |
| `src/plan_state.rs` | 1130 | REVISE | `NOT_V2` text (`:23`, `:192`); 11 fixed sections (`:27-56`) — G2 layout not done; no sections for requests, gate/visual accepts, approvals, review runs |
| `src/nav.rs` | 761 | REVISE (light) | `Target::Finding{store,id}` (`:31-34`) needs the renamed store; no `Target` for a review run, cell or a flow-less review scope; `Target::Milestone` keyed by checkpoint id |
| `src/rollup.rs` | 635 | KEEP | keys `WORKER_PREFIX = "plan-worker-"` (`:21`); milestone taken from `task.checkpoint` (`:128`, `:150-160`) — rename follows the snapshot field if tomlctl renames it |
| `src/actions.rs` | 1500 | REVISE | CUT the v1 transitions `DEFER/WONTFIX/VERIFIED/WONTAPPLY/DISCARD` (`:70-74`), `offered` rows for Review/Optimise/PlanReview (`:93-96`), `REVIEW_/OPTIMISE_CATEGORIES` + `CLASSIFY_FIELDS` (`:138-156`), `classify_form`/`classify_plan` (`:291`, `:527`), `writable` for v1 refs (`:160`), `STATUS_COMPANIONS` use (`:9`, `:32-41`); KEEP backlog DISMISS/RESOLVE/REOPEN, tier, focus, capture/request/note/answer/withdraw; `input_target` (`:951-962`) writes `ledger = review/optimise/plan-review` targets |
| `src/form.rs` | 579 | KEEP | generic modal fields |
| `src/scroll.rs` | 104 | KEEP | |
| `src/keys.rs` | 838 | REVISE (light) | `e` → `OpenClassify` (`:89`) is v1-only (severity/effort/category of R/O items); digit keys follow `Surface::ALL` |
| `src/state.rs` | 648 | REVISE (light) | saved per-surface group/sort is **positional in `Surface::ALL` order** (`:29`); removing three surfaces silently re-maps saved arrangements — needs a key-based or versioned format |
| `src/theme.rs` | 836 | REVISE (light) | `checkpoint` token (`:62`, `:229`, `:375`) — rename to `milestone` if the vocabulary goes; `deferral_badge` exists only for execution-record deferral entries |
| `src/theme/sets.rs` | 283 | KEEP | |
| `src/clipboard.rs` | 165 | KEEP | |
| `src/ledger.rs` | 799 | REVISE | `Kind` (`:17-43`) Review/Optimise/PlanReview + `From<LedgerKind>`; `StatusClass::of` (`:94-101`) is the v1 status vocabulary (`fixed`, `applied`, `verified-clean`, `wontfix`, `wontapply`, `discarded`, `promoted`); `FindingRow` (`:104+`) and the plan-review row are v1; KEEP backlog rows and `InputRow` |
| `src/flows.rs` | 293 | REVISE | `FlowEntry.status/plan_path` from `context.toml` via `flow_list_matching` (`:13-60`, `:160`); `ScopeEntry`/`Scopes` over `LedgerKind` (`:83-147`) are the v1 flow-less ledgers; tests use `docs/plans/<slug>.md` (`:208-228`) |
| `src/diff.rs` | 151 | REVISE | `record_added` (`:19`, `:65-78`) counts execution-record arrivals |
| `src/model.rs` | 959 | REVISE | `plan_path`, `flow_status`, `policy: Policy` (`:22-25`, `:46-50`); `Checkpoint.verification/commits` (`:214-230`) joined from the execution record; `RecordEntry` (`:232-275`) and its index (`:417`, `:518-532`); `item_agents` by v1 ledger item id (`:345`, `:426-434`, `:508`) |
| `src/model/plan.rs` | 693 | REVISE | header says "v2 records" (`:1`, `:416`); `Plan` (`:142-163`) lacks `request`, `gate_accept`, `visual_accept`; `Decision` lacks `class`; `Handover` lacks `blocks`, `ready_check`, `note`; `Attempt` lacks `sources`, `problem`; `GateRound` lacks `tree`, `pre_gate`; `GateCommand` lacks `base_*`, `tier`, `source`; `Milestone` (`:93-101`) lacks `after`, `ui`, `ui_states`, `ui_controls`, `baseline_*`, `external_gates`, `gate_reruns` (cf. `tomlctl/src/plan/schema.rs:286-690`, `tomlctl/src/tasks/schema.rs:437-466`) |
| `src/authored.rs` | 160 | KEEP | kinds mirror tomlctl; visual notes are dropped tomlctl-side (see Gaps) |
| `src/transcript.rs` | 540 | KEEP | JSONL tail, version-anchored |
| `src/watch.rs` | 699 | REVISE | `Wake::Scope(LedgerKind)` / `Wake::NewScope(LedgerKind)` (`:31-35`), `scope_named` over v1 scope dirs (`:70-74`); `RepoFile` backlog/inputs (`:44-67`) KEEP; nothing watches `.implement-v2-runs/` or a flow-less review dir |
| `src/source.rs` | 1743 | REVISE | `Feed::Ledger(LedgerRef)` (`:98-99`) and the v1 scope document (`:70`); flow-file wake routing to per-kind ledger feeds; needs a review-store feed and a progress feed |
| `src/source/scan.rs` | 725 | REVISE | `Fingerprint` over `SNAPSHOT_INPUTS` (`:18-32`, `:636`) includes `execution-record.toml`; `FlowTimes.ledgers: [bool; 3]` (`:107-123`) is v1 ledger presence; v1 scope rebuild (`:216-260`); `ledger_read_if_changed` (`:343`) |
| `src/source/mode.rs` | 856 | REVISE | per-scope miss streak keyed by `LedgerKind` scope dirs (`:9`, 6 non-test hits) |
| `src/source/doc.rs` | 482 | REVISE (light) | `Finding` doc request (`:42`, `:91` `tomlctl::review_finding`); test store `.claude/review-v2/doc.toml` + `command = "review-v2"` (`:401-407`) |
| `src/runtime.rs` | 1824 | REVISE | `feeds_for` (`:716-748`) subscribes `LedgerKind::ALL` flow/scope ledgers; `feed_surface` (`:751-760`); `--once` ledger path; activity target via absolute `transcript_path` (`:384`, `:1051`) |
| `src/writer.rs` | 699 | REVISE | `WriteRequest::Transition`/`Classify` (`:24-39`) and their dispatch to `ledger_transition`/`ledger_classify` (`:216`, `:223`) are v1-only; KEEP `Restore` (backlog undo via `ledger_restore_many` `:225`), backlog triage/tier/focus (`:232-236`), inputs add/answer/withdraw (`:237-244`), `ensure_process_root` (`:201`) |
| `src/hook.rs` | 442 | KEEP | harness-neutral; `RecordResult.item_ids` (`:38`) becomes dead once v1 ledger dispatch goes |
| `src/pane.rs` | 379 | KEEP | herdr pane open/focus/lock |
| `src/presence.rs` | 130 | KEEP | running-view marker |
| `src/herdr.rs` | 298 | KEEP | herdr CLI wrapper |
| `src/setup.rs` | 977 | KEEP | installs matcher-less async `SubagentStart`, `SubagentStop`, `TeammateIdle` (`:22`) and Codex `SubagentStart`/`SubagentStop` (`:24`); keys on no command or agent name |
| `src/diagram/{mod,glyph,order,paint,position,reduce,route,subset}.rs` | 4868 | KEEP | layout over the task DAG only |
| `src/view/mod.rs` | 1126 | REVISE (light) | surface dispatch; `initials` doc example `implement-deep` (`:73`) |
| `src/view/header.rs` | 740 | REVISE | `latest_flow_event` from the execution record (`:15-21`, `:28-50`); `flow_status` + `policy.checkpoints` chips (`:291-303`); tab counts/short labels Rv/Op/PR (`:109-160`, test `:481` "Rv2+3 Op1 PR Bl In Pl4") |
| `src/view/footer.rs` | 680 | REVISE (light) | key hints include classify `e` |
| `src/view/layers.rs` | 1124 | REVISE | checkpoint rows (`:36`, `:74-80`, `:262`, `:319`, `:577-610`) draw verdict + commits from the execution record; `badges` (`:489-500`) from record `deferral` entries |
| `src/view/ego.rs` | 1397 | REVISE (light) | `◆ <checkpoint>` chip (`:482-485`) |
| `src/view/details.rs` | 1494 | REVISE | `checkpoint` fact with record verdict (`:276-283`), `phase` fact (`:284`), v1 bodies Action/Detail/Acceptance/Dependency note (`:352-363`), "Record" section (`:367-373`) + `record_lines` (`:730-755`); `item_content` (`:476-622`) renders v1 finding rows; KEEP backlog facts (`:623-697`), agents, frontier lines |
| `src/view/items.rs` | 1089 | REVISE | `empty_text` names `/review`, `/optimise`, `/review-plan` (`:181-200`); column titles/classifier/anchor for v1 kinds (`:387-410`, `:571`); `agent_chip` by v1 item id (`:594`); generic table stays for backlog and a future findings surface |
| `src/view/inbox.rs` | 814 | KEEP | needs-you + questions + records; grows with `needs_of` |
| `src/view/plan.rs` | 371 | REVISE | G2 layout; `NOT_V2` (`:256`, `:363-368`) |
| `src/view/plan_details.rs` | 1139 | REVISE (light) | renders the records it models; extend with the missing fields above; test `workflow implement-v2-milestone` (`:960`) |
| `src/view/task_spec.rs` | 665 | KEEP | test `review-v2.toml` (`:518`) rename only |
| `src/view/selector.rs` | 248 | REVISE | lists flows, "no tasks" ledger-only flows and v1 flow-less ledgers (`:21-85`) |
| `src/view/legend.rs` | 533 | REVISE (light) | "checkpoint, its verdict and commits" (`:216-217`), deferral badge |
| `src/view/{activity,doc,doc_view,fmt,form,links,markdown,panel,table,themes}.rs` | 2489 | KEEP | `doc_view.rs:344,360` test store names rename only |
| `tests/cli.rs` | 659 | REVISE | `--once --ledger` on `fixtures/review-ledger.toml` (`:316-403`); hook case dispatches `implement-deep` with `tasks show 1 --slug` (`:505-520`); `once_selects_the_v2_task…` (`:212-220`) |
| `tests/fixtures/snapshot.json` | 769 | REVISE | `policy`, `record` (7 entries incl. `verification`, `checkpoint`), checkpoint A verification+commits, agents `implement-lite`/`implement-deep`, `plan_path docs/plans/demo-flow.md`, finding store `.claude/flows/demo-flow/review-v2.toml` (`:128`), workflows `plan-v2-investigate` / `implement-v2-milestone` (`:554`, `:566`, `:580`) |
| `tests/fixtures/review-ledger.toml` | 92 | CUT | v1 review ledger; replace with a review-store fixture |
| `tests/fixtures/backlog.toml` | 110 | KEEP | `promoted_to = "docs/plans/…"` (`:31`, `:108`) is data; revisit only if promotion targets change |

## REVISE details

### R1. Item surfaces: Review / Optimise / Plan-review (v1 ledgers)
- `surface.rs:17-40` `Surface::{Review, Optimise, PlanReview}`; `:96-110`; `:113+` groups.
- `ledger.rs:17-43` `Kind`; `:85-101` `StatusClass`; `:104+` `FindingRow`.
- `actions.rs:70-74`, `:93-96`, `:138-156`, `:160`, `:291`, `:527`; `writer.rs:24-39`, `:216`, `:223`; `keys.rs:89` (`e`).
- `runtime.rs:716-760`; `source.rs:98-99`; `source/scan.rs:107-123`, `:216-260`, `:343`; `source/mode.rs` scope streaks; `watch.rs:31-35`, `:70-74`; `flows.rs:83-147`; `view/selector.rs:21-85`; `view/header.rs:109-160`; `view/items.rs:181-200`, `:387-410`, `:594`; `view/details.rs:476-622`.
- `--ledger`: `cli.rs:36-38`, `main.rs:48`, `:176`; `tests/cli.rs:316-403`.
Cut the three v1 kinds and their writes; keep the generic item table, filter/group/sort, marks/undo/CAS plumbing, and re-point them at the review store (see Gap 1).

### R2. Execution record, checkpoint verdicts, `[policy]`, `context.toml` status
- `model.rs:22-25`, `:46-50`, `:214-275`, `:417`, `:518-532`; `diff.rs:19`, `:65-78`; `app.rs:2249`.
- `view/header.rs:15-50` (latest status-transition/reconcile row), `:291-303` (flow status, policy chip).
- `view/layers.rs:74-80`, `:577-610` (checkpoint row: record verdict + commits), `:489-500` (deferral badge); `view/details.rs:276-283`, `:367-373`, `:730-755`; `view/ego.rs:482-485`; `view/legend.rs:216-217`.
- `source/scan.rs:18-32`, `:636` (`SNAPSHOT_INPUTS` fingerprints `execution-record.toml`).
v2 equivalents already in the snapshot: milestone gate standing (`model/plan.rs` `gate_standing`, from `[[gate_round]]`), task-row `commit`, `running_milestone`, run timeline from `[[run]]`. The checkpoint row should become a milestone row (gate standing, round count, accepted-gate mark, task commits); the header's flow event should come from the plan's stage/last run/approval rather than a record entry. Note that v2 flows still carry a v1-shaped `context.toml` (`[artifacts]` naming review-ledger / execution_record) and an `execution-record.toml` holding one `plan-v2` status-transition (e.g. `.claude/flows/v2-soak-fixes/`); what replaces flow status is a tomlctl decision (cross-area).

### R3. v1 task-row fields on screen
`view/details.rs:284` (`phase`), `:352-363` (Action, Detail, Acceptance, Dependency note). v2 rows still write `action`, `detail`, `effort`; `phase`, `acceptance`, `deps_note`, `heading_depth`, `phase_depth`, `ref`-as-heading-slug are markdown-import residue (`acceptance = ""` on every v2 row). Drop once tomlctl drops them from the row schema.

### R4. Agent attribution by v1 ledger item
`model.rs:345`, `:426-434`, `:508` and `view/items.rs:594`: running-agent chips on item rows via `segments.item_ids` (`R/O/P` ids from the `ledger: … items:` dispatch line, `tomlctl/src/agents/correlate.rs:264-271`). v2 review agents are dispatched per cell with a bare `ledger: .claude/flows/<slug>/review-v2.toml` line (`claude/skills/review-v2-engine/SKILL.md:37`), so they attribute to the flow but to no cell or finding.

### R5. Inputs targets
`actions.rs:951-962` writes `ledger = review|optimise|plan-review` + `items` for change requests and notes; the inputs contract (`claude/skills/flow-contract-user-inputs/SKILL.md`, field table) enumerates `review`, `optimise`, `plan-review`, `backlog`, `plan`. Worker questions (`ledger = "plan"`, `items = [task id]`) and their answers already work end-to-end (`implement-v2-engine/references/questions.md:36` relies on glimpse answers). The `request`/`note` targets need a v2 review-store target (finding `F` ids, optionally run) instead of the three v1 ledgers.

### R6. Plan model gaps and G2 layout
`model/plan.rs:142-163` and siblings (list above); `plan_state.rs:27-56` section order; `view/plan.rs`. G2's chosen layout (outline of sections with counts and warning marks, Health/Handovers/Milestones first; reader pane with full wrapped records; `!`/`?` one-char marks) is recorded but unbuilt.

### R7. Saved state is positional
`state.rs:29`: per-surface arrangements saved "in `Surface::ALL` order". Removing three surfaces shifts every later surface's saved group/sort onto the wrong surface. Switch to keyed entries (the `Surface::key()` already exists) in the same change.

### R8. Naming hits for the "v2" rename
- Code text: `plan_state.rs:3`, `:23` (`NOT_V2` = "not a v2 flow: it has no plan store"), `:192`; `view/plan.rs:1`, `:256`, `:363`; `model/plan.rs:1`, `:416`; `source/doc.rs:2`, `:42`; `nav.rs:143`; `surface.rs:26`.
- Store paths in tests/fixtures: `review-v2.toml` (`view/task_spec.rs:518`, `view/doc_view.rs:344`, `:360`, `fixtures/snapshot.json:128`), `.claude/review-v2/doc.toml` + `command = "review-v2"` (`source/doc.rs:401-407`), workflow names `implement-v2-milestone` / `plan-v2-investigate` (`fixtures/snapshot.json:554-580`, `view/plan_details.rs:960`).
- Docs: `README.md:111, 228, 249, 272, 673`; `CLAUDE.md` structure paragraph; `tests/cli.rs:212-220`.
- glimpse has no hard-coded `review-v2.toml`, `.review-v2-runs` or `.implement-v2-runs` path in non-test code: the finding store path arrives from `[[finding_links]].store`, so the rename is data plus tomlctl's `review_finding` guard (`tomlctl/src/lib.rs:151-158`, store must resolve under `.claude`).
- Agent-type keys: `rollup.rs:21` `plan-worker-` (not "v2"; survives unless workers are renamed). Test data uses `implement-lite`/`implement-deep` (`plan_state.rs:842-927`, `model.rs:751`, `view/activity.rs:189`, `view/layers.rs:1121`, `view/details.rs:1044`, `view/plan.rs:300`, `view/ego.rs:1006`, fixture agents) — swap to `plan-worker-*`.

## Gaps for full modernisation (ranked by value to a user running /plan → /implement → /review → /apply)

1. **Review store feed and triage (G1, now mandatory).** Nothing lists findings; after the cut the Review/Optimise/Plan-review tabs have no source. Needs: a tomlctl library read facade over the review store (runs, findings with kind/severity/lens/family/status/blocked_on/tier/apply_flow+apply_task/latest verdict, reproductions), flow-local and flow-less (`.claude/review-v2/<scope>.toml` today, not watched or listed by glimpse); one Findings surface (or code/perf/plan families as three) with v2 status classes (`unverified`, `open`, `refuted`, `merged`, `parked`, `dismissed`, `deferred`, `backlogged`, `converted`, `resolved`, `scheduled`, `superseded`); links finding ↔ fix task (already one way via `finding_links`) ↔ reproduce verdict. `triage-and-close.md:202` must change with it.
2. **Live milestone progress and gate progress.** `.implement-v2-runs/<slug>/progress.json` (state running/draining/done/stopped, counts, per-task agent/executor, current gate round/scope/run_dir; `claude/skills/tomlctl/references/plan-progress.md:12-43`) and the gate runner's `gate-run-list` feed exist for "glimpse or a Claude Code mod" (`implement-v2-engine/SKILL.md:105`, `drain.md:17`) but glimpse reads neither. Today a running gate is invisible until `[[gate_round]]` is written at the end.
3. **Needs-you completeness.** `surface.rs:850-910` lists parked tasks, undone handovers and the latest report's `needs_person` entries. Missing: mid-run worker requests awaiting a ruling (`[[request]]`, 12 in v2-soak-fixes, unmodelled), findings awaiting triage or a decision answer (`blocked_on = decision`), a plan awaiting approval or a review waiver, a milestone whose gate failed its last round (gate-accept path), failed task rows awaiting replan, open review escalations.
4. **Plan tab readability (G2).** Outline + reader layout as chosen; plus the unmodelled records (requests, gate accepts, visual accepts, decision `class`, handover `blocks`/`ready_check`, attempt sources/problem, milestone `after`/`ui`/baseline proofs).
5. **Triage writes for findings.** The v2 equivalents of glimpse's v1 ledger moves are `tomlctl review triage` modes: dismiss, defer(+trigger), reopen, park (advisory only), resolve, backlog-ref, answer (decision block), and `--picks` (the user's apply picks that `/apply-v2` reads). None has a library facade; glimpse would need CAS-guarded facade calls (`--expect-status`) like the backlog ones.
6. **Milestone row in the task views.** Replace the execution-record checkpoint row with gate standing, round, accepted/waived gate, and the milestone commit(s); show `after` ordering and deferred milestones (`defer_reason`).
7. **Visual pass verdicts.** `ui-inspector` notes land at `docs/flows/<slug>/notes/run/visual-<m>-<round>-<n>.md` (`claude/workflows/implement-v2-visual.js:159`), which `tomlctl/src/plan/authored.rs:85-90` refuses (run notes must be `task-<n>.md`), so they are unlisted; `[[visual_accept]]` is unmodelled.
8. **Review runs and agents.** Run/cell/wave progress of a live review (cells sealed, verdicts pending, escalations) and attribution of review agents to cells; today review agents show only as unattributed flow agents (R4).
9. **Drain control.** `tomlctl plan drain --request` is a pure control write a user could reasonably fire from glimpse during a long milestone; not offered.
10. **Agent `model` and relative transcript paths** (G3 second half; B-06a30af5 decided: store `transcript_path` relative to the session's project dir, resolve on read in `tomlctl agents` and glimpse `app.rs`).

## Triage actions: what survives

| Action | Store | Fate |
|---|---|---|
| Backlog dismiss / resolve / reopen (`m`), tier, focus queue (`F`, ranks), undo | `.claude/backlog.toml` via `backlog_triage`, `backlog_set_tier`, `backlog_focus`, `ledger_restore_many(Backlog)` | KEEP |
| Capture (`n`), note, request (`r`), answer, withdraw | `.claude/inputs.toml` | KEEP; request/note targets need the review-store ledger value (R5) |
| Review defer / wontfix / verified-clean / reopen; optimise defer / wontapply; plan-review discard | v1 ledgers via `ledger_transition` | CUT; v2 equivalent `review triage` dismiss / defer / reopen / resolve / park / backlog-ref |
| Classify severity / effort / category (`e`) | v1 ledgers via `ledger_classify` | CUT; v2 findings have no user-editable classification verb (severity is the verifier's) |
| Apply selection | none in v1 glimpse | NEW: `review triage --picks` records `apply_picks` that `/apply-v2` reads; the natural "feed /apply" action |
| Decision-block answer | none | NEW candidate: `review triage --answer-file` (≤800 chars, free text) — overlaps the "free text goes to inputs.toml" rule |
| Worker request ruling | none | candidate only if requests are user-ruled; `plan request` rule is currently the orchestrator's |

## tomlctl coupling (every library use, non-test unless marked)

| Item | Sites | Fate |
|---|---|---|
| `validate_slug` | `cli.rs:200`; `source/scan.rs:65`, `:225`, `:250` | stays |
| `discover_repo_root` | `flows.rs:171` | stays |
| `flow_list_matching` | `flows.rs:160` | REVISE: reads `context.toml` `status`/`plan_path` (v1 registry shape) |
| `snapshot_if_changed` | `source/scan.rs:319` | REVISE: shape loses `record`, `policy`, checkpoint `verification`/`commits`, `plan_path`, `flow_status` |
| `SNAPSHOT_INPUTS` | `source/scan.rs:19`, `:32`, `:636` | REVISE: drops `execution-record.toml` (`tomlctl/src/lib.rs:74-80`) |
| `authored_list` / `authored_read` | `source/scan.rs:357`; `source/doc.rs:76` | stay; classify visual notes |
| `review_finding` | `source/doc.rs:91` | stays, renamed store; grows into a list/read facade |
| `LedgerKind` | `app.rs:14`, `flows.rs:9`, `ledger.rs:13`, `runtime.rs:32`, `source.rs:30`, `source/scan.rs:8`, `source/mode.rs:9`, `watch.rs:22`; tests `actions.rs:977`, `view/selector.rs:139`, `writer.rs:273`, `view/mod.rs:1043` | DISAPPEARS (enum is exactly the three v1 ledgers, `tomlctl/src/ledgers.rs:35-75`) |
| `LedgerRef` | `actions.rs:9`, `app.rs:14`, `ledger.rs:13`, `main.rs:48`, `runtime.rs:32`, `source.rs:30`, `source/scan.rs:8`, `watch.rs:22`, `writer.rs:14`, `writes.rs:10`; tests `app.rs:3626`, `:3703`, `:3827`, `nav.rs:454`, `view/details.rs:1237`, `view/items.rs:677`, `:816`, `:1071`, `view/mod.rs:936`, `:1041`, `:1073` | SHRINKS to `Backlog` (and `File` only if `--once --ledger` survives); `Flow`/`Scope` are v1 |
| `STATUS_COMPANIONS` | `actions.rs:9`, `:32-41` | DISAPPEARS (v1 item statuses, `tomlctl/src/items.rs:2327-2338`) |
| `RestoreRow` | `actions.rs:9`, `writer.rs:14` | stays (backlog undo) |
| `ledger_read` | `main.rs:176`; tests `ledger.rs:551`, `view/details.rs:1238`, `writer.rs:436` | narrows to backlog |
| `ledger_read_if_changed` | `source/scan.rs:343` | narrows to backlog |
| `ledger_scopes` | `source/scan.rs:216` (rebuilt locally); test `source.rs:1703` | DISAPPEARS (v1 flow-less ledgers); replace with review-store scopes |
| `ledger_transition` / `ledger_classify` | `writer.rs:216`, `:223` | DISAPPEAR |
| `ledger_restore_many` | `writer.rs:225` | stays for backlog |
| `ensure_process_root` | `writer.rs:201` | stays |
| `backlog_triage` / `backlog_set_tier` / `backlog_focus` / `backlog_focus_plan` | `writer.rs:232-236`; `actions.rs:689` | stay |
| `BACKLOG_MANAGED_FIELDS`, `BACKLOG_TIERS`, `BacklogFocus`, `BacklogTriage` | `actions.rs:9-10`, `app.rs:14`, `surface.rs:1360`, `writer.rs:14` | stay |
| `inputs_add` / `inputs_answer` / `inputs_withdraw` / `inputs_read_if_changed` / `inputs_path` | `writer.rs:237-244`; `source/scan.rs:45`, `:350`; `watch.rs:59` | stay; the `ledger` vocabulary changes |
| `record_agent` | `hook.rs:283` | stays; attribution rules are tomlctl's (`agents/correlate.rs:252-330`) |

New facades glimpse needs: review store read (list + scopes, revision-gated like `ledger_read_if_changed`), review triage (CAS on status), optionally `plan progress` read and `plan drain` request.

## Hooks and herdr wiring

- `glimpse setup` (`setup.rs:22-24`) installs matcher-less async exec-form `SubagentStart`, `SubagentStop`, `TeammateIdle` (Claude Code) and `SubagentStart`, `SubagentStop` (Codex, shell form), plus a herdr popup keybinding (`ensure-pane --focus`). No command names, no agent types, no v1 coupling.
- `glimpse hook` (`hook.rs:200-245`) skips cwd outside any `.claude/flows`, calls `tomlctl::record_agent` in-process, and on a recorded `start` inside herdr opens/reuses the pane unless a glimpse already runs for the repo. KEEP.
- Attribution lives in tomlctl (`agents/correlate.rs:252-330`): `tasks show <ids> --slug <s>` (v1 `/implement` dispatch; the v2 workers' prompts also contain it, `claude/workflows/implement-v2-milestone.js:201`), `plan view --slug <s> --for worker --task <n>` (v2), and `ledger: .claude/flows/<s>/(review-ledger|optimise-findings|plan-review-findings|review-v2).toml items: [ROP]n` (v1 apply; v2 review emits it without items). A recorded row needs the flow's `context.toml` (`agents/record.rs:559-567`).
- Workflow-dispatched agents are recorded (e.g. `plan-cold-reader` from `subagents/workflows/wf_…` in `.claude/flows/v2-soak-fixes/agents.toml`); `transcript_path` is absolute (`\\?\C:\Users\…`), B-06a30af5.
- herdr: `pane.rs` / `herdr.rs` / `presence.rs` KEEP; `launch_line` pwsh quoting untouched by this work.

## Cross-area notes

- **tomlctl snapshot** (`tomlctl/src/tasks/snapshot.rs:46-210`, `snapshot_record.rs`): owns `record`, `policy`, checkpoint facts, `flow_status`, `plan_path`. Whoever cuts the execution record and `[policy]` changes the snapshot; glimpse's model/views follow. Decide whether `[[checkpoints]]` (still written by `plan milestone add` as the membership carrier) is renamed to milestones in the store or only in display.
- **tomlctl ledgers facade** (`tomlctl/src/ledgers.rs`, `lib.rs:163-250`, `tests/library_facade.rs`): the glimpse-facing v1 surface; deleting it breaks glimpse at compile time, so both must move in one milestone (the shared workspace clippy gate compiles both).
- **Flow registry / `context.toml`**: v2 flows still get a v1-shaped `context.toml` (`[artifacts]` naming review-ledger, execution-record) and `flow_list` reads `status`/`plan_path` from it; `record_agent` refuses a flow without `context.toml`. If the flow survey drops `context.toml`, glimpse's flow list, header status and hook recording all need a new source.
- **Review rename** (`review-v2.toml` → likely `review.toml`, `.claude/review-v2/` → ?): the `ledger:` dispatch regex (`agents/correlate.rs:268`) and `review_finding`'s path guard move with it; glimpse's flow-wake routing should treat the review store as its own feed.
- **inputs contract** (`flow-contract-user-inputs`): `ledger` enum loses `review`/`optimise`/`plan-review` as v1 ledgers; decide the v2 target name and `items` id shape (F ids, per flow or scope).
- **Authored listing** (`tomlctl/src/plan/authored.rs:65-100`): visual notes in `notes/run/visual-*.md` are rejected; settle notes and cold reads are fine.
- **Docs that describe glimpse's gaps** must change with the work: `claude/skills/review-v2-engine/references/triage-and-close.md:202`; `docs/ideas/v2-pipeline.md:239` ("tracks apply activity the way it tracks implement" — true only via fix tasks); `backlog-capture/SKILL.md:81-120` (keeps).
- **Root CLAUDE.md** describes glimpse as "live ratatui view of a flow's task graph and running agents" and lists the hook's `glimpse/**/*.rs` fmt gate — unaffected.
- Open backlog items in glimpse's area that the rework touches: B-3d7b3a14 ("parked" means two things: ledger `StatusClass::Parked` vs task `Parked` — dissolves when v1 ledgers go), B-54a6997f (`--once` cannot open details), B-06a30af5 (relative transcript paths), B-886bbbd8 (install os error 5 during a session), plus diagram items B-317ed123, B-29b27f75, B-7ffd9652 and backlog-surface B-8d86ceb4, B-a0ce71a9, B-1f1084a3 (unaffected).

## Open questions for the user

1. **Findings surfaces:** one Findings tab with a family facet (code / perf / plan), or keep three tabs (Review, Optimise, Plan-review) fed by the review store's families? Tab count also decides digit keys and the saved-state migration.
2. **Triage from glimpse:** should glimpse write review-store dispositions (dismiss, defer, reopen, park, resolve, backlog-ref) and the apply picks (`--picks`) directly, or stay read-only on findings and route intent through `inputs.toml` requests that `/review` or `/apply` acts on? (v1 glimpse wrote ledger dispositions directly; v2 triage is currently a carrier step.)
3. **Live run view:** how prominent should a running milestone/gate be — a header strip from `progress.json`, a panel on the Tasks surface, or its own surface? And should glimpse offer the drain request as a key?
4. **Plan tab (G2):** confirm the recorded outline + reader layout still stands, and which of the unmodelled records (mid-run requests, gate/visual accepts, approvals, review runs) belong there versus in needs-you.
5. **Review runs:** is a live view of a review run (cells, waves, verdicts pending, escalations) wanted, or only the resulting findings?
6. **Flow-less reviews:** should `.claude/review-v2/<scope>.toml` stores (renamed) appear in the flow selector the way v1 flow-less ledgers did?
7. **`--once --ledger`:** keep a headless render for an arbitrary review-store file (for tests and screenshots), or drop it and test through fixtures only?
