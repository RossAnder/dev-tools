# Survey 5: repo-level docs, state data and lumina footprint

Repo: /home/ross/dev/dev-tools at 450c9be0 (working tree has unrelated edits under claude/, tomlctl/). Read-only survey, 2026-12-14.
Verdicts: CUT (delete), KEEP, REVISE (edit in place), MOVE (relocate, maybe rename), RENAME (drop "v2").

---

## 0. Headline counts

| Item | Count |
|---|---|
| Flow dirs under `.claude/flows/` | 77 |
| v2 flows (have `plan.toml`) | 18: 16 approved, all `plan stage` = `done` but context `status = in-progress`; 2 `draft` with no milestones (`v2-carry-forward`, `v2-visual-loop`) |
| v1 flows | 59: 55 `review`, 2 `complete`, 1 `in-progress` (lumina-interactive-prompts), 1 `draft` (lumina-spa-crud) |
| v1 flows that are lumina work | 29 (16 named `lumina-*` plus 13 others whose scope is `lumina/**`) |
| Tracked files in the 59 v1 flow dirs | 548 files, ~139k lines |
| v1 ledger files (flow-local plus repo-level) | 96 files: 1,245 merged, 1,101 fixed, 81 applied, 124 open, 14 deferred, plus smaller statuses |
| Open or deferred v1 findings | 138 (66 lumina, 72 not) |
| ...already captured as backlog items | 4, all already `resolved` in the backlog (see section 1.4) |
| ...mirrors of v2 findings | 27 (`jiggly-exploring-robin` R22-R49 carry `v2_ref` into that flow's `review-v2.toml`) |
| `docs/plans/` | 87 files, ~35k lines, every one a v1 markdown plan or a sidecar of one |
| `docs/flows/` | 18 dirs, 944 files, all v2, no v1 leftovers |
| Registry `.claude/active-flow.toml` | 74 entries: 58 v1, 16 v2 (`flow-tracking-overhaul`, `v2-carry-forward`, `v2-visual-loop` are not registered) |
| Backlog `.claude/backlog.toml` | 802 items: 736 resolved, 53 open, 13 dismissed. 419 have a v1 `origin` (14 of them open). 14 open items name a v1 flow in `flow` |
| `.claude/inputs.toml` | 9 records, none filed against a v1 ledger or flow |
| lumina outside `lumina/` | ~25 files to edit or delete (section 4) |
| `lumina/` crate | 370 tracked files, 127,948 lines; last commit 2026-09-28 |
| `claude/plugins/lumina-story-blocks/` | 33 files, 5,225 lines |

---

## 1. `.claude/` state

### 1.1 Flow dirs: v2 (KEEP, 18)

`plan stage` was run for each one. "v1 files present" means files the v1 harness defined that still sit in the dir.

| Slug | Status (context) | plan stage | v1 files present |
|---|---|---|---|
| glimpse-v2-visibility | in-progress | done | context, execution-record (0 entries), PROGRESS-LOG |
| human-only-handovers | in-progress | done | same |
| implement-v2-run-hardening | in-progress | done | same, plus tracked `gates/*.log` |
| mid-run-requests | in-progress | done | same, plus `gates/` |
| milestone-cadence | in-progress | done | same |
| milestones-by-dependency | in-progress | done | same, plus `gates/` |
| review-v2-cells-and-handoff | in-progress | done | same |
| tomlctl-audit-fixes | in-progress | done (review_delta non-empty) | same, plus `gates/` |
| tomlctl-test-and-gate-cost | in-progress | done | same, plus `gates/` |
| v2-apply | in-progress | done | same |
| v2-carry-forward | draft | design (no milestones) | context, execution-record; no PROGRESS-LOG |
| v2-harness-tuning | in-progress | done | same |
| v2-run-loop | in-progress | done (review_delta non-empty) | same, plus `gates/` |
| v2-soak-fixes | in-progress | done (review_delta non-empty) | same, plus `gates/` |
| v2-ui-fidelity | in-progress | done | same |
| v2-usage-audit-gaps | in-progress | done | same, plus `gates/` |
| v2-verify-early | in-progress | done (review_delta non-empty) | same, plus `gates/` |
| v2-visual-loop | draft | design (no milestones) | context, execution-record; no PROGRESS-LOG |

None of the v2 flows holds a `review-ledger.toml`, `optimise-findings.toml` or `plan-review-findings.toml`. All of them do hold these v1-era files:

- **`execution-record.toml`**: one `status-transition` entry from `agent = "plan-v2"` (`plan approved at <sha>`). The v2 plan engine still writes it (`claude/skills/plan-v2-engine/references/approve.md:211-221`, which calls `tomlctl flow record` and then `flow render-progress-log`).
- **`PROGRESS-LOG.md`**: present in 16 flows, an empty rendered table.
- **`context.toml`**: its `[artifacts]` block still points at `review_ledger`, `optimise_findings` and `plan_review_findings` paths that do not exist. Its `[tasks]` counters are v1-era too. v2 still uses `context.toml` for status, binding and registry data (`flow list`, `flow doctor`, `plan approve`).

The `gates/` logs are tracked: 22 files across 8 flows. This happens even though `.implement-v2-runs/` is ignored.

Total v1-era files tracked inside v2 dirs: 88 (context, execution-record and PROGRESS-LOG, each with its sidecar where one exists). Whether to drop them depends on open question Q3.

### 1.2 Flow dirs: v1 (CUT, 59)

**Lumina (29).**
- `lumina-*` (16): epic-focus-semantics, interactive-prompts (in-progress), mcp-schema-foundation, project-repo-links, pty-followups, pty-jsonl-tail, pty-service, schema-deepening, spa-crud (draft), story-planning-round-2, -3, -4, -5, story-planning-workflow, ui-design-embed, vertical-slice.
- Others with `lumina/**` scope (13): binary-jumping-yao, composed-painting-truffle, declarative-frolicking-cerf, eventual-leaping-metcalfe, full-slice-flow-dogfood, groovy-growing-yeti, harness-session-corpus, inherited-launching-wilkes, joyful-singing-crane, repo-clone-path-resolution, serene-jumping-kitten, sprint-lifecycle-worktree-substrate, vectorized-brewing-boole.

**Not lumina (30).**
- tomlctl, glimpse and harness work: eventual-churning-sunrise, federated-beaming-hollerith, flow-tracking-overhaul (complete), giggly-conjuring-brook, glimpse-ux-backlog, harness-progressive-disclosure, harness-progressive-disclosure-gate-tooling (complete), harness-progressive-disclosure-wave-1, harness-progressive-disclosure-wave-2, lively-twirling-babbage, polymorphic-wondering-magpie, precious-frolicking-steele, proud-leaping-conway, snoopy-beaming-lecun, temporal-snuggling-pnueli, tomlctl-backlog-capture, tomlctl-followups, tomlctl-followups-round-2, tomlctl-items-sweep-clusters, twinkling-hopping-otter, unified-singing-gem, whimsical-hugging-puppy, woolly-greeting-rainbow.
- v1 flows that built v2 (7). Their plans are the v2 design history: review-system-v2, review-v2-first-run-repairs, toasty-wobbling-stonebraker, shimmying-marinating-bumblebee, we-ve-just-implement-the-shimmying-kettle, jiggly-exploring-robin, v2-planning.

**Odd contents to note before deleting:**
- `jiggly-exploring-robin` is a v1 flow that holds a v2 store, `review-v2.toml`, with 35 findings: 29 `exported` (to its own v1 ledger as R22-R49), 3 superseded, 1 converted, **1 open defect (F30)** and **1 parked advisory (F8)**. This is a v2 store in a v1 flow (Q7).
  - F30: "v2 puts install/link landing work in milestone gates, but the gate always runs keep_going…"
  - F8: "plan handover set now updates handovers in place, yet review still refuses every handover target…"
- `review-system-v2/` holds `HANDOFF.md` (a paused v1 `/implement` handoff) and `archive/` (pre-rewrite plan and tasks copies). CUT.
- `flow-tracking-overhaul/.vet-events.ndjson` and `lumina-story-planning-round-2/.ops-stage.ndjson` are tracked leftovers. CUT.
- `lumina-epic-focus-semantics`, `lumina-spa-crud` and `lumina-ui-design-embed` have a `plan-review-findings.toml` with no sidecar. Harmless, since they are CUT.

### 1.3 Repo-level v1 ledgers and stores

| Path | Verdict | Contents |
|---|---|---|
| `.claude/review-ledger.toml` | n/a | Does not exist. Flow-less review ledgers live in `.claude/reviews/` |
| `.claude/optimise-findings.toml` | n/a | Does not exist. Flow-less ledgers live in `.claude/optimise-findings/` |
| `.claude/optimise-findings/lumina-db-repo.toml` (+sha) | CUT | lumina; 17 items, 4 open (O7, O10, O11, O14) |
| `.claude/plan-review-findings/precious-frolicking-steele.toml` (+sha) | CUT | 13 open plan-review findings on a long-landed plan |
| `.claude/reviews/pty-worktree-trust-preseed.toml` (+sha) | CUT | lumina; 9 items, none open |
| `.claude/reviews/recent.toml` (+sha) | CUT | 12 items, none open |
| `.claude/reviews/statusline.toml` (+sha) | CUT | 63 items, 1 open (R63, a statusline `Shrink` refactor) |
| `.claude/plans/` (19 files) | CUT | Old Claude Code plan-mode plans, their agent sub-plans and one `*-review-findings.toml` (50 items, merged or discarded) |
| `.claude/review-v2/` | n/a | Does not exist in this clone. The rename work applies to code and docs only |
| `.review-v2-runs/`, `.implement-v2-runs/` | n/a | Neither exists in this clone. `.implement-v2-runs/` is in `.gitignore`. `.review-v2-runs/` is NOT ignored and NOT present (memory: un-ignored on purpose 2026-11-12), but root CLAUDE.md:40 still says it is git-ignored |

### 1.4 Open v1 findings and backlog capture

The backlog has no structured link back to a ledger row: its `source`, `found_by` and `discovered_in` fields are absent. Matching used three signals:
- the "Moved from review ledger R<n> (<flow>)" phrase in `context`
- the `dedup_id`
- the ledger id together with the flow
- summary token overlap of at least 0.35 (Jaccard)

Of the 138 open or deferred v1 findings, the ones already captured are:

| Ledger row | Backlog | Backlog status | Signal |
|---|---|---|---|
| review-system-v2 R1 (deferred) | B-8a4b923f | resolved (toasty-wobbling-stonebraker) | "Moved from review ledger R1", text 1.00 |
| review-system-v2 R2 (deferred) | B-faca904c | resolved | "Moved from review ledger R2", text 0.89 |
| review-system-v2 R41 (deferred) | B-c2c975d1 | resolved | "Moved from review ledger R41", text 1.00 |
| review-v2-first-run-repairs R24 (deferred) | B-c866bda9 | resolved (v2-harness-tuning) | flow match, text 0.69 (probable) |

Other backlog-to-ledger links:
- B-ed369a76 (open) says "Moved from review ledger R35 (federated-beaming-hollerith)". That ledger row is no longer open, so nothing is lost when the flow is cut.
- B-5d5bf09e (resolved) is a meta item about jiggly's export, not a capture of R22-R49.

**Discarded, no backlog counterpart: 134.**

Lumina (66):
- groovy-growing-yeti O9-O20 (12)
- harness-session-corpus O6, O7
- lumina-pty-service P17, P18, P20, P21
- lumina-story-planning-round-3: 34 open plus 6 deferred
- lumina-story-planning-round-4 R35
- lumina-story-planning-workflow R64
- lumina-ui-design-embed R32
- repo-clone-path-resolution R9
- `.claude/optimise-findings/lumina-db-repo` O7, O10, O11, O14

Not lumina (68). These touch code that stays, listed for the user's awareness, not to relitigate:
- eventual-churning-sunrise R20 (deferred, tomlctl `OutputOpts` needs-plan)
- harness-progressive-disclosure R2 (deferred), harness-progressive-disclosure-wave-2 (12 plan-review rows with no id)
- jiggly-exploring-robin R22-R49 (27, v2 engine code, all mirrored in its `review-v2.toml`)
- lively-twirling-babbage O10 (tomlctl spawns `git rev-parse`; probably made stale by woolly-greeting-rainbow)
- temporal-snuggling-pnueli O13, R2, R31 (glimpse undo guard, ledger facade JSON)
- tomlctl-backlog-capture R67, R68, R71, R73, R76, R77
- twinkling-hopping-otter O6
- v2-planning R63
- whimsical-hugging-puppy R78
- `.claude/plan-review-findings/precious-frolicking-steele` (13)
- `.claude/reviews/statusline` R63

### 1.5 Registry `.claude/active-flow.toml` (REVISE: keep the file, prune its entries)

v2 still reads and writes this registry: `plan approve` stages it (approve.md:230), and `apply-v2-engine/SKILL.md:216` checks it.
- Drop the 58 v1 entries, every v1 flow except `flow-tracking-overhaul`, which is unregistered.
- Keep the 16 v2 entries.
- Several bindings scope `docs/plans/...` globs, all of them on v1 entries.

### 1.6 `.claude/inputs.toml` (KEEP)

9 records:
- 3 handled captures.
- 3 question and answer pairs, all `ledger = "plan"` on v2 flows (tomlctl-audit-fixes, v2-run-loop, v2-soak-fixes). The answers I5, I7 and I9 are still `status = "new"`.

No record names a v1 ledger (`review`/`optimise`) or a v1 flow. The `flow-contract-user-inputs` contract's `ledger` vocabulary may still list v1 ledgers. That is another surveyor's area.

### 1.7 `.claude/backlog.toml` (KEEP; the data is mostly historical)

- 419 items have a v1 `origin` (implement 255, review-apply 86, review 42, optimise 13, review-plan 7, plan-new 6, implement-deep 6, optimise-apply 4): 398 resolved, 7 dismissed, **14 open**. `origin` is provenance, so keep it as history.
- 377 items carry `flow` = a v1 slug that will no longer exist. 14 of them are open:
  - review-system-v2: B-47120642, B-e922f5cb
  - federated-beaming-hollerith: B-62578e1d, B-9295751c, B-38bbf4e5, B-e4e3e248, B-ed369a76
  - glimpse-ux-backlog: B-317ed123, B-29b27f75, B-7ffd9652
  - giggly-conjuring-brook: B-8d86ceb4, B-a0ce71a9, B-1f1084a3
  - jiggly-exploring-robin: B-3d7b3a14

  These become dangling references (13 items already point at the foreign flow `site-worker-new-strapi`, so dangling refs are tolerated).
- `promoted_to` / `resolved_flow` name v1 flows and `docs/plans/*.md` paths, for example `docs/plans/tomlctl-followups.md` (16 items) and `task-store-polish` (15). All are resolved or historical.
- Open items whose text relies on v1 commands. Each needs a re-word or a disposition:
  - **B-c5783e08**: about the `/review`/`/optimise` vet_events stamping. This is obsolete once v1 goes, so a candidate to dismiss.
  - **B-7b662012**, **B-b9b7e4c1** (pi "mini" workflow and `tomlctl classify`): they cite `/plan-new --backlog`, `flow-contract-*`, `/review`, `/optimise`. REVISE their text, or leave it as history.
- 9 items mention lumina, all resolved.
- `.claude/backlog-evidence/` does not exist in this clone. The `.gitignore` rules for it stay.

### 1.8 Other `.claude/` files

| Path | Verdict | Reason |
|---|---|---|
| `.claude/settings.json` `hooks.SessionEnd` (HTTP POST to `127.0.0.1:24817/api/sessions/ingest`) | CUT | lumina session-corpus ingest (ADR 0004). It fires against a dead port on every session end |
| `.claude/settings.json` `enabledPlugins."lumina@dev-tools-local": false` | CUT | lumina plugin |
| `.claude/settings.json` `plansDirectory: "docs/plans/"` | CUT | v1 plan location. Its consumers are v1 carriers, flow-bootstrap, `review-plan-v2` markdown mode (dropped) and `/backlog` (check) |
| `.claude/settings.json` `tomlctl.flowStoresTracked: true` | KEEP | `tomlctl flow tracking` reads it (`"source": "settings-legacy"`). Consider moving it to the non-legacy store |
| `.claude/settings.json` `permissions` | KEEP | Only `Bash(tomlctl *)`; no v1 command is named |
| `.claude/commit-conventions.toml` | REVISE | `allowed_scopes` has `lumina`, `web`, `lumina-web`, `lumina-story-blocks`. Comments map `lumina/`, `lumina/web/` and "claude/commands/ + flow-contract skills" to scopes and cite lumina frequency (248/400) |
| `.claude/gates.toml` | REVISE | Drop the `plan-corpus` gate (lines ~54-57). Change the `verify-(shared\|plan-story)-blocks` match (~59) to shared-blocks only |
| `.claude/review-lenses/config.toml` | KEEP | `harness-gates` check; fine |
| `.claude/ui-capture.toml` | KEEP | v2 UI capture fixture |
| `.claude/rules/documentation.md` | KEEP | |
| `.claude/skills/adopt-flow-registry/` | CUT | One-time legacy `.claude/active-flow` migration ("history-destroying") |
| `.claude/skills/testing-discipline/` | CUT or REVISE | Built around `/tdd` inside `/plan-new` flows. `/tdd` is dropped; what remains depends on `/test-bootstrap`'s fate (Q6) |
| `.claude/agents.toml` | n/a | Not present at repo level. Per-flow `agents.toml` files exist in v1 and v2 dirs |

---

## 2. `docs/`

### 2.1 `docs/plans/` (87 files): CUT all, MOVE one keeper (Q2)

Every file is a v1 markdown plan, or a `.premerge.md` / `.revised.md` sibling of one, or a supporting brief.

| Group | Files | Verdict |
|---|---|---|
| Plans of the 29 lumina v1 flows, plus lumina briefs (`companion-ref-cas-adoption-brief`, `corpus-stitch-and-dreaming-seam`, `git-execution-companion-grill-background`, `lumina-auq-pty-parsing-brief`, `lumina-interactive-prompts.preflight`, `full-slice-flow-dogfood-CENSUS`, `-FOLLOWUP`) | ~45 | CUT |
| Plans of the 23 non-lumina, non-v2-design v1 flows, plus `harness-progressive-disclosure/PILOT-LESSONS.md` | ~25 | CUT |
| Orphan v1 plans with no flow (`delegated-shimmying-clarke`, `flow-commands-hardening`, `specialised-flow-agents`, `tomlctl-capability-gaps`) | 4 | CUT |
| `*.premerge.md` (8) and `*.revised.md` (8) | 16 | CUT. `.gitignore` ignores `*.premerge.md`, yet these are tracked |
| **`v2-planning.md`** (798 lines) | 1 | **MOVE** (Q2). Memory and docs call it the settled v2 planning design. It is cited live by `claude/skills/plan-v2-engine/references/open-and-challenge.md:230` ("the surfacing risk in `docs/plans/v2-planning.md`"), by `docs/ideas/v2-pipeline.md` (lines 4, 22, 243: "where this file disagrees with that plan, the plan wins") and by v2 flow notes (`milestones-by-dependency/notes/elaboration-procedure.md`, `v2-ui-fidelity/notes/surface-mechanics.md`, `task-21.md`, `human-only-handovers/notes/after-merge-corpus.md`). Suggested destination: `docs/design/planning.md`, with every citation updated. Its flow dir `.claude/flows/v2-planning/` is v1 and is cut |
| `review-system-v2.md` (1,269), `jiggly-exploring-robin.md` (v2 execution engine first slice), `we-ve-just-implement-the-shimmying-kettle.md` (plan-v2 carrier, cited by `docs/ideas/plan-v2-probes.md:3`), `shimmying-marinating-bumblebee.md`, `toasty-wobbling-stonebraker.md`, `review-v2-first-run-repairs.md` | 6 | CUT by default (git keeps them), or MOVE `review-system-v2.md` beside planning as the review design record (Q2). `jiggly-exploring-robin.md` is cited by `docs/ideas/v2-pipeline.md:12,24` and the milestones-by-dependency note |

Dependent cuts when `docs/plans/` goes:
- the `plan-corpus` step in `scripts/gate-stamp.sh` (lines 33-34, `ROOTS[plan-corpus]`)
- `.githooks/pre-commit` (~line 77, the `docs/plans/**/*.md` trigger)
- `tomlctl/tests/tasks_corpus.rs`
- the `plan-corpus` entry in `.claude/gates.toml`
- root CLAUDE.md lines 13, 15 and 105
- `scripts/doc-diff-gate.sh:169` (the `docs/plans/` exclude; harmless if left)

### 2.2 `docs/flows/` (18 dirs, 944 files): KEEP

All 18 are v2 flows (brief, design, notes). There are no v1 leftovers.
- `v2-carry-forward` and `v2-visual-loop` are drafts (brief plus backlog notes) that were never interviewed.
- Notes cite `docs/plans/v2-planning.md` and `jiggly-exploring-robin.md` (see 2.1). They are historical notes: either update the four citing notes after the move, or accept the stale paths.
- Slugs containing "v2" are Q4.

### 2.3 `docs/ideas/`

| File | Verdict | Reason |
|---|---|---|
| `claude-doctor-findings-2026-10-21.md` | CUT | Resolved; about v1 `/implement` lite gate and agent tuning |
| `dev-tools- Amp port plan.md` | REVISE | Live idea. Line 56 lists `flow-contract-*` among skills to port, and line 99 the v2 command names. Rename the filename to drop the space as well |
| `lumina-sprint-manager-worktree-merge-queue.md` | CUT | lumina |
| `plan-flow-mechanical-verification.md` | CUT | Targets `/plan-new`, `/review-plan`, `/implement` (18 v1 refs) |
| `plan-v2-probes.md` | KEEP, RENAME | Root CLAUDE.md:55 cites it ("`Lookup:` in `docs/ideas/plan-v2-probes.md`"). Line 3 cites `docs/plans/we-ve-just…` and line 460 `/implement` |
| `v2-pipeline.md` | REVISE, RENAME | v2 direction doc. Lines 15 and 36 describe v1 staying in use (`/tdd`, `/plan-update`), line 171 "Dropped from v1", line 273 `/review-plan` stats. It points at `docs/plans/v2-planning.md` as the source of truth, so update after the move |
| `v2-usage-audit-2026-12.md` | KEEP | Dated audit. G1 notes that glimpse reads only the v1 ledger kinds (relevant to the glimpse surveyor) |

### 2.4 `docs/adr/`: CUT all 6

All six are lumina ADRs:
- 0001 epic/focus
- 0002 sprint execution
- 0003 commit-checkpoint provenance
- 0004 harness session corpus (the lumina ingest that the SessionEnd hook feeds)
- 0005 sprint/worktree ownership
- 0006 git-execution companion

Each cites `lumina/CONTEXT.md` and v1 `docs/plans/*`. This leaves `docs/adr/` empty. The v2 design keeper could open ADRs there instead (Q2).

### 2.5 Other docs

| Path | Verdict | Reason |
|---|---|---|
| `docs/design/lumina-epic-focus-concepts.md` | CUT | lumina. It is the only file in `docs/design/`, so the directory empties (a candidate home for `planning.md`) |
| `docs/design_handoff_lumina_control/` (7 files, 164K) | CUT | lumina SPA design handoff |
| `docs/references/` (9 files: bun, dotnet-test, jest, nextest, pytest, rust-std, vitest, windows-sys, xunit) | KEEP | v2: implement-v2 finish step 8 promotes worker-found facts here |
| `docs/planning research.md` (298 lines) | KEEP, MOVE optional | Generic practitioner research on plan writing, not v1-specific. Optionally move it to `docs/ideas/` and drop the space from the name |

---

## 3. CLAUDE.md and README changes

### 3.1 Root `CLAUDE.md` (152 lines), paragraph pass

| Lines | Section / paragraph | Verdict | What changes |
|---|---|---|---|
| 1-11 | Developer setup | KEEP | |
| 13 | Hook paragraph | REWRITE | Cut "`scripts/verify-plan-story-blocks.sh` (the lumina-story-blocks §l.4 `Skill()`-dispatch gate)". Cut "a staged `docs/plans/**/*.md` path runs the plan corpus test". Re-check "carrier, flag-table, finding-class, skill…" against what `dispatch::tests` keeps once the v1 carriers go |
| 15 | gate-stamp paragraph | REWRITE | Drop the `plan-corpus` step and its roots (`docs/plans/`, `.claude/backlog.toml`). Change "A v2 plan in this repo…" to "A plan…" and "for the v2 engines" to "for the engines" |
| 17 | Deploy (`claude/` not deployed) | KEEP | |
| 21, 22, 24, 25 | Gotchas | KEEP | |
| 23 | Gotcha: `--no-verify` parity | REWRITE | Its example, `forbidden-working-tree-ops` across "the deep and lite implementers", belongs to `implement-*`, which are v1 agents (no v2 skill or Workflow dispatches them). Use `plan-worker-forbidden-ops` |
| 27-33 | Flow agent tiers | REWRITE | Line 29: the bucket names `research-lite`/`implement-lite`/`research-deep`/`implement-deep` are v1 agents, and v2 dispatches none of them (grep of the v2 skills, carriers and Workflows). Recast the section around `plan-worker-lite`/`-deep`. Line 31: keep the frontmatter-only tuning rule. "flow-bootstrap and verification are fixed utility agents": `verification` stays (review baselines) and `flow-bootstrap` is still counted in review-v2-engine SKILL.md:170 (cross-area). Line 33: keep the no-`name:` rule; cut the `/lumina:run-sprint` and `/implement` `checkpoints: milestones` pool exceptions and "`implement-*` / worker agents" |
| 35-45 | Review v2 | REWRITE, RENAME | 35: heading becomes "Review". 37: cut "run beside the untouched v1 commands" and rename the commands, engine and method. 39: KEEP. 40: rename `review-v2.toml`, `.claude/review-v2/`, `.review-v2-runs/`; cut "stage 0's `review sync-v1` stays only as a read-back…"; fix "are git-ignored", which is false per `.gitignore` and memory. 41-42: rename `review-v2-lenses`. 43: flow mode becomes the only plan mode, so cut "Markdown mode is unchanged" and the "in flow mode when…" conditional. 44: rename `plan-v2-review`, `review-v2-pipeline`. 45: rename `review-v2.js`, `link-v2-review.{ps1,sh}`, "every v2 command" |
| 47-56 | Planning v2 | REWRITE, RENAME | 49: cut "the v1 carriers cannot run it"; rename `/plan-v2`, `plan-v2-engine`, `/implement-v2`, `/review-plan-v2`. 51-56: rename `plan-v2-investigate`, `plan-v2-prove`, `docs/ideas/plan-v2-probes.md` |
| 58-66 | Implement v2 | REWRITE, RENAME | 60: cut "`/implement` still runs v1 plans; neither carrier runs the other's." 62: the writer-rule exception is "stated in the `flow-contract-task-store` skill", a v1-family skill, so it follows whatever replaces that skill. 65: cut "the `verification` agent serves the v1 carriers and is not dispatched for a v2 gate"; rename `.implement-v2-runs/`. 66: rename the Workflow scripts |
| 68-75 | Apply v2 | RENAME | 70: "inside the v2 chain", "refuses a v1 flow" (cut that clause), "a v2 review's". 72-75: KEEP after renames |
| 79 | Build discipline intro | REWRITE | The flow list "(`/implement`, `/implement-v2`, `/optimise-apply`, `/review-apply`, `/tdd`)" becomes the v2 commands. Cut "`lumina/target`" |
| 81 | Sub-agents bullet | REWRITE | "(`implement-*`, `plan-worker-*`, `research-*`)" becomes the v2 agents. Cut "or `bun run type-check` for the SPA" (lumina). "The rest of this bullet is for the other sub-agents" mostly served `implement-*`: decide what non-worker editing agents remain. The finding-class rule cites "`tasks.md` and the `flow-contract-task-store` skill" |
| 82 | Searching | KEEP | |
| 83 | Orchestrator bullet | REWRITE | Entirely v1 `/implement`: `verification` agent at two tiers, "cadence from the plan's `## Execution Policy`; legacy plans… per dependency batch", "Phase-3". Replace it with the v2 gate model (`tomlctl gate run-list`) |
| 87 | Build tuning: config profiles | REWRITE | Cut the corollary "`lumina/Cargo.toml`'s … opt-level = 2 is DEAD" |
| 88, 89, 91, 92, 94 | Build tuning | KEEP | |
| 90 | `--profile quick` (`lumina/.config/nextest.toml`, pty e2e) | CUT | lumina |
| 93 | `CARGO_INCREMENTAL=0` | REWRITE | Cut "lumina's own crate stays uncacheable…" |
| 98 | Build & test preface | REWRITE | "the orchestrator's `verification` step" is v1 |
| 100, 101, 106-108 | build, install, clippy, doc, audit | KEEP | |
| 102 | `flow render-progress-log` | CUT or KEEP | Depends on Q3 |
| 103 | `tasks check` | REWRITE | `--plan` drift and `tasks render --check` are v1 markdown render; keep only the store gate |
| 104 | nextest full suite | REWRITE | The `command_lint` "carrier↔CLI flag drift" and `carrier_invokes_required_skills` ("required `flow-contract-*` skills") gates are v1-carrier gates; update to what remains |
| 105 | `tasks_corpus` | CUT | v1 plans |
| 109 | Verifiers | REWRITE | Drop `verify-plan-story-blocks.sh` |
| 111-117 | Sibling crates | REWRITE | 115: cut the lumina bullet ("the successor to `tomlctl`"). 116-117: KEEP |
| 119-121 | Testing discipline | REWRITE or CUT | `/tdd` is dropped; the rest hinges on `/test-bootstrap` (Q6) |
| 123-127 | Task store | REWRITE | 125: cut (`flow-contract-plan-output-format`, the v1 markdown plan contract; the "no separate ad hoc plan format" line goes with it). 127: v1 throughout ("From `/plan-new` Phase 9", rendered `## Execution Policy`/`## Tasks`/`## Dependency Graph`, "rules binding `/plan-new`, `/implement`, `/review-plan` and `/plan-update`", "`tasks` group landed in 0.7.0"). Restate tasks.toml as written by `tomlctl plan` and keep the reinstall note |
| 129-131 | Commit conventions | KEEP | |
| 133-137 | Flow registry & plansDirectory | REWRITE | 135: cut (`plansDirectory`, `tomlctl.plansDirectories`). 137: cut (adopt-flow-registry). Keep one sentence: v2 uses `.claude/active-flow.toml` |
| 139-144 | Integrity sidecar | KEEP / REWRITE | 141 and 143 KEEP (143 cites `references/flow.md` "Line endings"; check it survives). 144: "before the first ledger write" and "`items backfill-dedup-id` is the deliberate exception" are v1 ledger verbs, so reword to stores |
| 146-152 | Backlog capture | KEEP / REWRITE | 148: KEEP. 150: "any other sub-agent on a `TANGENTIAL:` line" is the v1 implement/research channel (`backlog-candidates` shared block on `implement-*`); keep it only if a v2 agent still uses it. 151-152: KEEP |

### 3.2 Other CLAUDE.md files

| File | Anchors | Verdict |
|---|---|---|
| `lumina/CLAUDE.md` (163 lines), `lumina/web/CLAUDE.md` (32) | whole file | CUT (archive with the crate) |
| `glimpse/CLAUDE.md` | L3 ("item surfaces for the review, optimise, plan-review and backlog ledgers"), L5 ("review/optimise `severity`, `effort` and `category`… ledger facade"), L7 ("flow-less ledger dir", `ledger.rs`, `actions.rs`), L26-27 (ledger feeds, flow-less ledger dirs), L30 ("ledger facade"); also `flow-contract-user-inputs` at L5 | REVISE once glimpse's v1-ledger surfaces are cut or replaced by v2 review-store surfaces (glimpse code surveyor's call). L7 "a v2 flow's plan store records": drop "v2" |
| `statusline/CLAUDE.md` | L3 "(sibling of `tomlctl`/`lumina`)" | REVISE (one word) |

### 3.3 READMEs

| File | Anchors | Verdict |
|---|---|---|
| `README.md` (root, 2 lines) | | KEEP |
| `tomlctl/README.md` (720) | L5 (`review-ledger.toml`, `optimise-findings` schemas), L49-58 (`flow active`, `ensure-artifact` execution-record, `flow init` seeding execution-record, `flow record`), L94 ("a v2 flow's plan.toml"), L99 `review sync-v1`, L116 `review export-v1`, L160-162 `plansDirectory` json examples, L261 (`plan-update.md` PROGRESS-LOG columns), L326 ("bootstrapped by `/plan-new` or `/implement`"), capability table L499-641 (`flow_render_progress_log`, `tasks_import_plan`, `flow_record`, `review_sync_v1`, `review_export_v1`, "review-v2" in `owned_store_guard`/`review_store`, "v2 flow" in `plan_store`, "/implement-v2" in `milestone_schedule`) | REVISE, following the tomlctl verb cuts (tomlctl surveyor) |
| `glimpse/README.md` (686) | L6 ("session running `/implement`"), L13 (review/optimise fields), L108-111 (the four item surfaces over `review-ledger.toml`, `optimise-findings.toml`, `plan-review-findings.toml`; "a v2 flow's records"), L177-178 (flow-less `.claude/optimise-findings/<scope>.toml`, `.claude/plan-review-findings/`), L228/249/272 ("v2"), L651 (watch scopes), L673 ("v2 review finding") | REVISE with the glimpse code |
| `statusline/README.md`, `themes/README.md`, `config/nvim/README.md`, `themes/*/README.md`, `claude/plugins/question-guard/README.md` | none | KEEP |
| `claude/plugins/lumina-story-blocks/README.md`, `docs/design_handoff_lumina_control/README.md`, `lumina/web/README.md` | whole | CUT with lumina |

---

## 4. lumina footprint outside `lumina/`

**Settled by the user's scope update: lumina is deprecated, and nothing is preserved for it.** The whole crate (370 tracked files, 127,948 lines; Cargo workspace `core`, `server`, `protocol`, `companion` plus the Vue SPA `web/` and `.lumina/export/`; dormant since 2026-09-28), its plugin, its flows and every lumina-only piece leave the repo and are archived together. Anything shared with other parts of the repo is REVISE: strip the lumina part, keep the rest. (Items marked † in the table were conditional on the crate staying; they are now final: CUT where lumina-only, REVISE where shared.)

### Archive with lumina (every path that leaves the repo with it)

**Code and plugin**
- `lumina/`: whole tree, including tracked `lumina/.env`, `lumina/.lumina/export/**`, `lumina/CONTEXT.md`, `lumina/.config/nextest.toml`, `lumina/Cargo.lock`, `lumina/rust-toolchain.toml`, `lumina/CLAUDE.md`, `lumina/web/CLAUDE.md`, `lumina/web/README.md`, `lumina/web/bun.lock`
- `claude/plugins/lumina-story-blocks/` (33 files: CONVENTIONS.md, README.md, `.claude-plugin/plugin.json`, 29 skills)
- `scripts/verify-plan-story-blocks.sh`
- `.mcp.json` (its only server is lumina)

**Flow state**
- `.claude/flows/` lumina dirs (29):
  - lumina-epic-focus-semantics, lumina-interactive-prompts, lumina-mcp-schema-foundation, lumina-project-repo-links, lumina-pty-followups, lumina-pty-jsonl-tail, lumina-pty-service, lumina-schema-deepening, lumina-spa-crud
  - lumina-story-planning-round-2, -round-3, -round-4, -round-5, lumina-story-planning-workflow, lumina-ui-design-embed, lumina-vertical-slice
  - binary-jumping-yao, composed-painting-truffle, declarative-frolicking-cerf, eventual-leaping-metcalfe, full-slice-flow-dogfood, groovy-growing-yeti, harness-session-corpus, inherited-launching-wilkes, joyful-singing-crane, repo-clone-path-resolution, serene-jumping-kitten, sprint-lifecycle-worktree-substrate, vectorized-brewing-boole
- `.claude/optimise-findings/lumina-db-repo.toml` (+ `.sha256`)
- `.claude/reviews/pty-worktree-trust-preseed.toml` (+ `.sha256`)

**Plans for those flows** (`docs/plans/`, ~45 files)
- The 29 flows' plans, with their `.premerge.md` / `.revised.md` siblings:
  - binary-jumping-yao(+premerge), composed-painting-truffle, declarative-frolicking-cerf, eventual-leaping-metcalfe
  - full-slice-flow-dogfood(+premerge, -CENSUS, -FOLLOWUP), groovy-growing-yeti, harness-session-corpus(+premerge), inherited-launching-wilkes, joyful-singing-crane(+revised)
  - lumina-epic-focus-semantics(+revised), lumina-interactive-prompts(+preflight), lumina-mcp-schema-foundation, lumina-project-repo-links, lumina-pty-followups, lumina-pty-jsonl-tail(+revised), lumina-pty-service, lumina-schema-deepening(+revised), lumina-spa-crud
  - lumina-story-planning-round-2, -3, -4(+revised), -5(+premerge), lumina-story-planning-workflow, lumina-ui-design-embed, lumina-vertical-slice(+revised)
  - repo-clone-path-resolution, serene-jumping-kitten(+premerge), sprint-lifecycle-worktree-substrate(+premerge), vectorized-brewing-boole(+premerge)
- Lumina briefs: companion-ref-cas-adoption-brief, corpus-stitch-and-dreaming-seam, git-execution-companion-grill-background, lumina-auq-pty-parsing-brief

**Docs**
- `docs/adr/0001`-`0006` (all six)
- `docs/design/lumina-epic-focus-concepts.md`
- `docs/design_handoff_lumina_control/` (7 files)
- `docs/ideas/lumina-sprint-manager-worktree-merge-queue.md`

**Lumina-only lines removed from shared files** (archive the excerpt with lumina if the history is wanted)
- `.claude/settings.json`: the `hooks.SessionEnd` block and `enabledPlugins."lumina@dev-tools-local"`
- `.claude/active-flow.toml`: the 29 lumina entries
- `claude/plugins/.claude-plugin/marketplace.json`: the `lumina` plugin entry
- `.gitignore`: `!lumina/web/bun.lock` and the SQLite `*.db*` block
- `.gitattributes`: the `*.sql` stanza
- `Cargo.toml`: the `"lumina"` in `exclude` and the comment
- `claude/skills/review-v2-lenses/SKILL.md`: the "## lumina mapping" section (L263-276)
- Root `CLAUDE.md`: the lumina lines and sections (3.1)

Every row below that was marked "Q1" or † is now final as stated.

| Path | Anchor | Action |
|---|---|---|
| `lumina/` | whole (incl. tracked `lumina/.env`, `.lumina/export/*.toml`, `CONTEXT.md`, `.config/nextest.toml`) | CUT (archive) |
| `claude/plugins/lumina-story-blocks/` | 33 files, 5,225 lines | CUT |
| `claude/plugins/.claude-plugin/marketplace.json` | `plugins[0]` "lumina", `metadata.description` "(lumina story/sprint blocks)" | REVISE: keep `question-guard` |
| `scripts/verify-plan-story-blocks.sh` | 140 lines | CUT |
| `.githooks/pre-commit` | L12 `"$ROOT/scripts/verify-plan-story-blocks.sh"` | REVISE |
| `.claude/gates.toml` | `verify-(shared\|plan-story)-blocks` match | REVISE |
| `scripts/doc-diff-gate.sh` | L169 `[.]lumina` in `EXCLUDE_RE`; L172 comment on "lumina requirement id" and `E<n>` execution-record ids | REVISE |
| `Cargo.toml` (root) | L3-5 comment, L8 `exclude = ["statusline", "lumina"]` | REVISE (shared: keep `statusline` exclude) |
| `.cargo/config.toml` | L2 comment "lumina's and statusline's included" | REVISE (comment only) |
| `tomlctl/Cargo.toml` | L45 comment on lumina's dependency graphs | REVISE (comment only) |
| `.gitignore` | `!lumina/web/bun.lock` and its comment; `*.db`, `*.db-shm`, `*.db-wal`, `*.db.*` "Local SQLite dev databases" (only lumina has them) | CUT (lumina-only lines; rest of `.gitignore` REVISE) |
| `.gitattributes` | `*.sql text eol=lf` stanza (no tracked `.sql` outside `lumina/`; the comment names the lumina migrations carve) | CUT (lumina-only stanza) |
| `.mcp.json` | the only server is `lumina` at `127.0.0.1:24817/mcp` | CUT (whole file). This also stops the "lumina MCP failed to connect" noise each session |
| `.claude/settings.json` | `hooks.SessionEnd` to `:24817/api/sessions/ingest`; `enabledPlugins."lumina@dev-tools-local"` | CUT |
| `.claude/commit-conventions.toml` | `allowed_scopes` and the comment map | REVISE |
| `.claude/optimise-findings/lumina-db-repo.toml` (+sha), `.claude/reviews/pty-worktree-trust-preseed.toml` (+sha) | | CUT |
| `.claude/active-flow.toml` | 29 lumina entries (117 mentions) | CUT (with the v1 prune) |
| `.claude/flows/` | 29 lumina flow dirs | CUT |
| `docs/plans/` | ~45 lumina files | CUT |
| `docs/adr/0001-0006`, `docs/design/lumina-epic-focus-concepts.md`, `docs/design_handoff_lumina_control/`, `docs/ideas/lumina-sprint-manager-worktree-merge-queue.md` | | CUT |
| Root `CLAUDE.md` | L13 (plan-story verifier), L33 (`/lumina:run-sprint`), L79 (`lumina/target`), L81 (SPA `bun run type-check`), L87, L90, L93, L109, L115 | REWRITE or CUT (section 3.1) |
| `statusline/CLAUDE.md` | L3 | REVISE |
| `claude/skills/review-v2-lenses/SKILL.md` | L263-276 "## lumina mapping" section | CUT |
| `claude/skills/backlog-capture/SKILL.md` | L32 "or a lumina" (restatement rule); L333, 359, 431 example `--area lumina/server/...` | REVISE L32; the examples are cosmetic |
| `claude/skills/backlog-clear/SKILL.md` | L27 "mirrors how lumina handles worktrees" | REVISE |
| `claude/skills/tomlctl/references/backlog.md` (L51, 125-127, 176-190, 303, 334-336), `backlog-edit.md` L38, `backlog-recipes.md` L49 | example paths `lumina/server/...` | Cosmetic. Optionally swap them for a surviving path such as `tomlctl/src/...` |
| `tomlctl/src/cli/types/backlog.rs` L185-186 (doc comment example), `tomlctl/src/backlog/{add,check,cluster,compact,evidence,ids,query}.rs`, `tomlctl/src/dedup.rs` L958, `tomlctl/src/tasks/parse_tasks.rs` L1236-1243/1784 (test fixture strings) | example and test strings | Leave; they are arbitrary strings, not dependencies. `parse_tasks.rs` dies with the v1 importer anyway |
| `tomlctl/tests/backlog_read.rs` (14), `backlog_write.rs`, `backlog_check_batch.rs`, `id_aliases.rs`, `list_grep.rs`, `review_query.rs`, `review_run_show.rs` | test strings | Leave |
| `tomlctl/tests/tasks_corpus.rs` L38 (`lumina-vertical-slice.md`) | | CUT (the whole test goes with `docs/plans/`) |
| `tomlctl/tests/fixtures/review_replay/u3/{run.toml,tracked.txt}` | snapshot of the tree at a past run | Leave (fixture) |
| `xtask/src/main.rs` L322-323 | test uses `"lumina"` as an unknown crate name | Leave. It still passes and arguably reads better after the cut |
| `glimpse/src/theme.rs` L708-725 | "luminance" (false positive) | n/a |

Outside the repo, the user's to judge:
- `~/.claude/CLAUDE.md` cites `/lumina:run-sprint` and the `/implement` milestones pool.
- `~/.claude/projects/-home-ross-dev-dev-tools/memory/MEMORY.md` has ~20 lumina entries and v1 notes.
- `~/.claude/plugins/cache/dev-tools-local/lumina/` is a cached plugin copy.
- `~/.claude/settings*.json` may enable the plugin or carry the 24817 hook.

---

## 5. Root-level config

| Path | Finding | Verdict |
|---|---|---|
| `Cargo.toml` | members `tomlctl`, `glimpse`, `xtask`; `exclude` lumina | REVISE (drop `"lumina"` from `exclude` and the comment) |
| `.cargo/config.toml` | `xtask` alias only; lumina comment | REVISE (comment) |
| `.gitignore` | lumina lines (section 4). `*.premerge.md` ("deleted by /plan-update complete") is v1 and can be CUT. `/.implement-v2-runs/` and its comment should be RENAMED. No rule for `.review-v2-runs/` (deliberate per memory); after the rename, decide whether `.review-runs/` stays tracked. `/BACKLOG-RUN.md` and backlog-evidence: KEEP | REVISE |
| `.gitattributes` | `*.sql` (lumina): CUT. `claude/agents/*.md` comment ("Two of them carry the shared blocks…"): fine. `.claude/**/*.toml` comment cites stores under `.claude/plans/` and `.claude/reviews/`, which are being cut, so reword | REVISE |
| `.git-blame-ignore-revs` | | KEEP |
| `.mcp.json` | lumina only | CUT |
| `.githooks/pre-commit` | plan-story verifier (L12), `docs/plans` / `plan-corpus` trigger | REVISE |
| `scripts/gate-stamp.sh` | `plan-corpus` step (L23 `STEPS`, L33-34) | REVISE |
| `scripts/shared-blocks.toml` | Blocks whose files are the v1 agents `implement-deep`/`-lite` (`forbidden-working-tree-ops`, `backlog-candidates`, `implementer-verification`, `implementer-report-lines`) and `research-deep`/`-lite` (`research-method`, `research-read-only`, `research-finding-record`, `research-delivering`, `tomlctl-for-agents`). Block names `plan-v2-note-writer` and `review-v2-store-writer` carry "v2". The L5-22 header narrates the v1 carrier migration | REVISE (follows the agent cuts); RENAME the v2 block names in the manifest and in the markers inside the agent files |
| `scripts/link-v2-review.{sh,ps1}` | v2 naming throughout. Entry lists name `commands/*-v2.md`, `skills/*-v2-*`, `workflows/*-v2*.js` | RENAME the files and entries. CLAUDE.md L45 cites them |
| `README.md` | | KEEP |
| `puzzles/crossword.html`, `herdr-tools/herdr trace.txt`, `config/nvim/`, `themes/` (57 files) | nothing v1, lumina or v2 | KEEP. `herdr-tools/herdr trace.txt` looks like a stray debug dump (not in scope) |
| `xtask/` | | KEEP |

---

## Cross-area notes

1. **v2 still writes v1-era flow files.**
   - `plan approve` (approve.md step 6) appends an execution-record `status-transition` and renders `PROGRESS-LOG.md`.
   - `context.toml` is the flow's status, binding and registry record.
   - v2 reads and writes `.claude/active-flow.toml` (approve.md:230, apply-v2-engine:216).

   So `flow record`, `render-progress-log`, `context.toml` and the registry cannot be cut blindly with the v1 contracts. Either keep them as v2 infrastructure, or change `plan approve` first (Q3). `context.toml [artifacts]` in every v2 flow names v1 ledger paths, which is a tomlctl `flow init` default worth removing.
2. **`review-v2-engine` still counts `flow-bootstrap`** among its dispatches (SKILL.md:170), and the review Workflow dispatches `verification`. Both agents are described in CLAUDE.md as v1 utility agents. Check with the skills and agents surveyor before cutting either.
3. **v2 dispatches no `implement-*` or `research-*` agent.** The only dispatched agents are `plan-*`, `review-*`, `ui-inspector` and `verification`. Cutting `implement-*`/`research-*` therefore empties several shared blocks (section 5) and the whole "Flow agent tiers" section. The `research-methods` skill is loaded by the research agents and by `plan-investigator` (shared `research-method` block), so it survives.
4. **The v2 review store still has v1 bridge vocabulary.** jiggly's `review-v2.toml` holds `status = "exported"` and v1 rows carry `v2_ref`; `tomlctl review sync-v1` and `export-v1` exist (tomlctl README L99, L116). These go with v1. Stores that still hold `exported` rows (only jiggly, which is cut) need no migration.
5. **CLAUDE.md is wrong about `.review-v2-runs/`.** Line 40 says it is git-ignored. It is not ignored (memory: un-ignored on purpose 2026-11-12), and no such dir exists in this clone. Fix this during the rename.
6. **16 approved v2 flows sit at `status = in-progress` with every milestone done.** The implement engine "does not move status" (report.md). A consolidation pass could close them to `complete` so `flow list` and glimpse stop showing them as live (Q5).
7. **Gates leave tracked files in v2 flow dirs.** 22 `gates/*.log` files are tracked under `.claude/flows/*/gates/`, although the gate run dir `.implement-v2-runs/` is ignored. This is benign, but the rename touches both.
8. **The `plan-corpus` gate exists only for v1 markdown plans.** Removing `docs/plans/` must remove, in one commit: the hook trigger, the gate-stamp step, the gates.toml entry, `tasks_corpus.rs`, and CLAUDE.md L13/15/105. Otherwise gate-stamp names a missing root.
9. **`.gitignore` contradicts tracked files.** It ignores `*.premerge.md`, yet 8 are tracked in `docs/plans/`. They are cut anyway.
10. **Some discarded findings are about v2 code.** `jiggly-exploring-robin` R22-R49 and `review-v2.toml` F30/F8 concern the v2 engine. Many are likely stale after the later v2 flows. Per the decision they are discarded; F30 and F8 are a v2 store's live rows (Q7).

---

## Open questions for the user

(Q1, whether the lumina crate goes, is settled: it is archived out of the repo, see section 4.)

2. **Q2: v2 design records now in `docs/plans/`.** Move `v2-planning.md`, which the plan engine skill and `docs/ideas/v2-pipeline.md` treat as authoritative, to `docs/design/planning.md` (or split it into ADRs)? Do the same for `review-system-v2.md`, or let it and the other five v2-building plans (`jiggly-exploring-robin`, `we-ve-just-implement-the-shimmying-kettle`, `shimmying-marinating-bumblebee`, `toasty-wobbling-stonebraker`, `review-v2-first-run-repairs`) go with git history?
3. **Q3: execution record, PROGRESS-LOG and `context.toml` in v2 flows.** Keep `execution-record.toml` and `PROGRESS-LOG.md` as part of the surviving harness (`plan approve` writes them), or drop them and change `plan approve` to record the transition elsewhere (for example the plan store)? This decides whether `flow record`, `render-progress-log` and `ensure-artifact` survive, and whether the 88 v1-era files in v2 dirs are kept.
4. **Q4: v2 flow slugs containing "v2".** Rename them or keep them: `glimpse-v2-visibility`, `implement-v2-run-hardening`, `review-v2-cells-and-handoff`, and every `v2-*` (10). A rename touches `.claude/flows/`, `docs/flows/`, the registry, ~200 backlog `flow`/`promoted_to`/`resolved_flow` fields and cross-note links. The recommendation is to keep them as historical identifiers.
5. **Q5: the 16 done-but-`in-progress` v2 flows.** Close them to `complete` as part of the consolidation?
6. **Q6: `/test-bootstrap` and the repo-local `testing-discipline` skill.** `/tdd` is dropped. Is `/test-bootstrap` (a v1-era command on `research-lite`) kept, ported or dropped? That decides whether CLAUDE.md "Testing discipline" and `.claude/skills/testing-discipline/` are rewritten or cut.
7. **Q7: the two live v2 findings inside v1 flow `jiggly-exploring-robin`.** `review-v2.toml` F30 (open defect) and F8 (parked advisory). Discard them with the flow, or file them as backlog items first?
