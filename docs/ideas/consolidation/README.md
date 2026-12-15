# Consolidation: cut v1, drop the v2 naming

Status: landed by the harness-consolidation flow (docs/flows/harness-consolidation/), with glimpse's modernisation (W8) left to its own plan.

Survey of 2026-12-14 cataloguing everything the cut and the rename touch. The five appendices in
this directory hold the file-by-file verdicts with line anchors; this page is the index, the
workstreams, the ordering constraints and the decisions still open. It is the input to a `/plan-v2`
brief, not a plan.

| Appendix | Scope |
|---|---|
| [survey-1-commands-skills.md](survey-1-commands-skills.md) | `claude/commands`, `claude/skills` (incl. tomlctl references), `.claude/skills`, `.claude/rules`, `.claude/review-lenses`, `gates.toml`, `commit-conventions.toml` |
| [survey-2-agents-infra.md](survey-2-agents-infra.md) | `claude/agents`, `claude/workflows`, plugins, themes, `scripts/`, `.githooks/`, settings and hooks, ignore files, config-dir links |
| [survey-3-tomlctl.md](survey-3-tomlctl.md) | every verb and module, schema fields, tests and fixtures, capabilities, `v2` literals, store migration |
| [survey-4-glimpse.md](survey-4-glimpse.md) | every module, the v1 views, gaps against the v2 flow system, tomlctl coupling, hooks |
| [survey-5-docs-data.md](survey-5-docs-data.md) | `.claude/` state, `docs/`, every CLAUDE.md and README, the lumina footprint, root config |

## Settled decisions (user, 2026-12-14)

1. v2 is the only harness. Clean, ruthless cut of every v1 piece v2 supersedes or that has no
   standalone value; no v1 compatibility, fallback or reader anywhere.
2. The `v2` naming goes everywhere, and stores and directories are migrated to plain names.
3. `/review-plan-v2`'s markdown mode is dropped: plans are reviewed only as v2 flows.
4. `/tdd` is dropped.
5. lumina is deprecated: the crate, its plugin, its flows and every lumina-only piece leave the
   repo, archived together; a shared file is stripped of its lumina part.
6. Open v1 ledger findings are discarded unless already backlog items.
7. The named agents stay for ad hoc use (implement-*, research-*, verification and the v2
   agents); their v1 dependencies are rework, not cuts.
8. glimpse is fully modernised onto the v2 flow system.
9. Every recommendation in "Decisions" below is accepted as written (user, 2026-12-14),
   with D25 amended: every non-v2 flow, in every repo, counts as closed and ready for removal;
   nothing is finished first.
10. v2 flows untouched for two weeks are closed (done 2026-12-14, see "Flows closed").

## Scale

| Area | Cut | Revise | Rename |
|---|---|---|---|
| Commands and skills (221 files) | 31 files: 9 v1 commands, 13 v1 `flow-contract-*` skills (19 files), `format-contract`, `break-set-baseline`, `adopt-flow-registry` | 108 (26 only drop `v1_category`) | 32 |
| Agents, Workflows, infra | `flow-bootstrap` (D5), lumina plugin, `verify-plan-story-blocks.sh`, `herdr-tools/herdr trace.txt`, the `plan-corpus` gate step | ~27, incl. all 19 kept agents | 6 Workflows, 2 link scripts |
| tomlctl source (167k lines) | ~15k lines in 22 whole files, ~9k trimmed in kept files (~14%) | | review store name in 6 places, `v2_ref`, run dirs, help strings |
| tomlctl tests | ~9.6k lines in 17 files, ~6k trimmed; `tasks/` and `render/` fixtures | dispatch gates naming v1 carriers | |
| glimpse (68 src files) | no whole file; the v1 ledger tabs, execution record and checkpoint verdicts inside 34 files | 34 src + 5 others | |
| This repo's data | 59 v1 flow dirs (548 files, ~139k lines), 87 `docs/plans/` files, `.claude/plans/`, `.claude/reviews/`, `.claude/plan-review-findings/`, repo ledgers, 58 registry entries | backlog: 14 open items naming deleted flows, 3 depending on v1 commands | 14 `review-v2.toml` stores |
| lumina | 370 files (~128k lines) in `lumina/`, 33 plugin files, 29 flow dirs, ~45 plans, 6 ADRs, `.mcp.json`, the SessionEnd ingest hook | lumina lines in settings, marketplace, commit-conventions, ignore files, `Cargo.toml`, `doc-diff-gate.sh`, lens catalogue | |

## Beyond this repo

The harness and the `tomlctl` binary are machine-wide, so both the cut and the rename land in every
repo at once. Seven other repos use the flow system:

| Repo | v2 flows | review stores | v1 flows (status) |
|---|---|---|---|
| advantage-portal-feeds | 5 in-progress | 5 | 1 review |
| my-advantage-tech | 6 in-progress | 5 | 1 review |
| partnerhub_pages | 2 in-progress | 2 | 3 review, 6 complete, **3 in-progress** |
| reportdesignkit | 8 in-progress, 1 complete | 8 | 31 review, 13 complete, **3 in-progress** |
| strapi-server | 1 in-progress | 1 | 1 draft, 1 review, 2 complete, **1 in-progress** |
| tieout | 1 in-progress | 1 | none |
| tradewinds-portal | 1 in-progress (flows git-ignored) | 1 | none |

Consequences: the store migration must be a repo-agnostic tool run in each repo, in the same
window as the binary install (a renamed binary cannot open an unmigrated store); any v2 run open in
another repo at that moment breaks; the 7 in-progress v1 flows elsewhere lose their commands (D25).

## Workstreams

Ordered by dependency. Each line names the appendix section that holds the detail.

**W1. Decouple v2 from v1.** v2 stops calling, reading or writing anything v1, with v1 still in
place, so every later cut is a pure deletion.
- Review stage 0 resolves the flow with one `tomlctl flow resolve` call and states its own
  flow-less `<scope>` rule; the envelope, `flow-contract-flow-context` and `flow-bootstrap` lose
  their last caller (S1 §3 R1; S2 finding 1).
- Plan family becomes flow-only: move the floor, `plan-checks` and `plan-executor` rules out of
  `/review-plan-v2`'s markdown section first, then rewrite the 7 plan lenses and `dry-run` in record
  terms, collapse 4 checks onto their flow sections, cut `format-contract` and
  `break-set-baseline`, drop `plan_section`/`anchor_old`/`anchor_new`; `plan-executor`,
  `review-surveyor`, `review-sweeper` lose their markdown paths (S1 R8; S2 finding 3).
- Write out `review schedule`'s selection rule, today defined by reference to `export-v1`
  (S1 R10); then cut `sync-v1`, `export-v1`, `exported`, `exported_as`, `export_ledger`.
- `v1_category`: validator and the 31 lens files change in one commit (S3 finding 10).
- `plan approve` and `plan open` stop writing the execution record and `PROGRESS-LOG.md` (D1).
- A flow closer, which nothing provides once `/plan-update` goes (D2).
- Lint and profile baselines stop reading `## Verification Commands` (S1 R7); measurement drops
  the v1 baselines and `--outcomes` (D9).
- commit-conventions' `/implement` carve-out keys on a token only v1 emits (D13).
- Fix while there: `/implement-v2` and `/apply-v2` require the `verification` agent at pre-flight
  though only UI capture and review baselines use it; `apply-v2-engine:17` says gates run through it.

**W2. Data close-out (this repo, then each other repo per D25).**
- Delete the 59 v1 flow dirs and their registry entries, `docs/plans/` (after moving the keepers,
  D19), `.claude/plans/`, `.claude/reviews/`, `.claude/plan-review-findings/`, repo-level ledgers.
- Before deleting: file `jiggly-exploring-robin`'s v2 findings F30 (open defect) and F8 (parked)
  to the backlog (D16); settle `exported` findings (D15). The 4 v1 findings already captured as
  backlog items are resolved there; nothing else carries over (S5 §1.4).
- Backlog: re-point or close the 14 open items naming deleted flows and the 3 whose text depends
  on v1 commands (B-c5783e08, B-7b662012, B-b9b7e4c1).
- Close the 16 finished v2 flows once the closer exists (D2, D17).
- `docs/plans/` goes in one commit with the `plan-corpus` wiring: hook trigger, `gate-stamp.sh`
  step, `gates.toml` entry, `tasks_corpus.rs`, CLAUDE.md lines 13, 15, 105 (S5 finding 4).

**W3. Archive lumina** (D24 for the mechanism). Every path in S5 §4 "Archive with lumina"; edit the
shared files (settings SessionEnd hook and plugin entry, `marketplace.json`, commit-conventions
scopes, `.gitignore`, `.gitattributes`, root `Cargo.toml` exclude, `tomlctl/Cargo.toml:45`
comment, `doc-diff-gate.sh`, `.githooks/pre-commit:12`, lens catalogue). Nothing in tomlctl is
lumina-only; `blocks verify` stays (S3 §9).

**W4. Cut the v1 harness.** The commands, skills, agent, checks and skill in the Scale row; the v1
reference docs under `claude/skills/tomlctl/references/` (S1 §2); `shared-blocks.toml` blocks that
lose carriers, and repin the `forbidden-working-tree-ops` hash in `cli/dispatch/tests/skills.rs`
(S2 finding 4); dispatch gates that name v1 carriers (`skills.rs`, `finding_classes.rs`, the
execution-record contract test); `settings.json` `plansDirectory`; config-dir unlinking (W6).
Remove v1-meaning text before W6 renames, or lines like `measurement.md:111` start describing the
new commands (S1 finding 2).

**W5. Make the kept generic agents standalone.** `implement-*`, `research-*`, `verification`:
rewrite descriptions that list only v1 call sites (the main session reads them to choose), strip
ledger ids, `FILE-BUDGET`/`DISPATCH`, the vet step, task-store and execution-record rules; keep the
`cheap-in-file` and cross-cut halves `backlog-capture` relies on (S2 §Agents).

**W6. Rename.** Commands to `/plan`, `/implement`, `/review`, `/optimise`, `/review-plan`
(D14), `/apply`; skills (S1 §0 list), Workflows (S2 §Workflows, D21), link scripts (D20).
Constraints: skill renames that agents preload, and Workflow names checked by `lint.rs:1376`, land
in one commit with every caller; Workflows hard-code `review-v2.toml` in the `ledger:` line
(`review-v2.js:105,140`, `plan-v2-review.js:76-77`, `harness.test.mjs:257`). Store migration per
S3 §6 with D4's names: `git mv` store and sidecar, rewrite `[[runs]].command` (34 rows here) and
`[[finding_links]].store` (103 rows here), rebuild sidecars (they embed the file name), verify with
the new binary; one review-store file-name constant instead of six. Config dir: about 37 links
dangle after the cut; the link tool prunes dangling links into the repo and leaves outside links.
Running sessions keep the old `SKILL.md` and agent bodies; a restart picks up the new names.

**W7. Prune tomlctl.** Verb and module verdicts in S3 §1–2: `flow` envelope, init, doctor (v1
checks), record, render-progress-log, ensure-artifact, find-plans, stale; `tasks` import-plan,
render, `check --plan`, batches, train, the `[policy]` parser and markdown row fields (D3); `items`
clusters, orphans, find-duplicates, sweep, backfill-dedup-id and the ledger code (D6);
`array-append`, `integrity refresh`; `inputs` ledger kinds (D7); `backlog triage --to <plan path>`
(D8); ~30 capabilities. The ledger facade goes in the same milestone as glimpse's ledger views.

**W8. Modernise glimpse.** Cut the Review/Optimise/Plan-review ledger tabs, execution-record
header and checkpoint verdicts, `[policy]`/`plan_path` display, v1 inputs targets. Build, ranked
(S4 §Gaps): review-store read facade and a Findings surface with v2 status classes (D23); triage
writes through CAS-guarded facades, including apply picks for `/apply`; live milestone and gate view
from `.implement-v2-runs/<slug>/progress.json`; a complete "needs you" list (worker requests,
findings awaiting triage, approval pending, failed gate round, failed tasks); the G2 Plan tab
layout and the unmodelled plan records; a milestone row replacing the checkpoint row; visual-pass
notes, which `plan/authored.rs:85-90` refuses to list today. Saved layout state is positional in
`Surface::ALL` (`state.rs:29`): removing tabs needs a state migration or reset.

**W9. Docs.** Root CLAUDE.md (~30 paragraphs, S5 §3.1), `glimpse/`, `tomlctl/` CLAUDE.md and
READMEs, `docs/ideas/` (4 of 7 go, S5 §2.3).

**Stale text found on the way** (not v1, fix in passing): the `file-edits` block says the tree is
Windows with MSYS; `doc-diff-gate.sh` blocks v1 id prefixes `[OWTP]`, not v2 `F`/`U`; CLAUDE.md
says `.review-v2-runs/` is git-ignored (it is not); `themes/README.md` documents an uncommitted
`scripts/themes.sh`; the 16 finished v2 flows still read `in-progress`.

## Flows closed (2026-12-14)

Closed with `tomlctl set .claude/flows/<slug>/context.toml status complete`, the v2 flows whose last
touch was before 2026-11-30. Last touch is the latest commit to `.claude/flows/<slug>/` or
`docs/flows/<slug>/`, or the mtime of an uncommitted or ignored file there (committed files'
mtimes are not used: a checkout rewrites them).

- dev-tools (12): human-only-handovers, glimpse-v2-visibility, tomlctl-test-and-gate-cost,
  milestone-cadence, milestones-by-dependency, v2-apply, v2-harness-tuning, mid-run-requests,
  review-v2-cells-and-handoff, v2-ui-fidelity, implement-v2-run-hardening, v2-usage-audit-gaps.
- reportdesignkit: package-design-tools, overlay-folds. partnerhub_pages: site-worker-new-strapi,
  preview-cpu-trim. advantage-portal-feeds: fxlink-feed, reference-feeds. These four repos hold
  the change uncommitted.

Still open in dev-tools: v2-run-loop, v2-verify-early, v2-soak-fixes, tomlctl-audit-fixes
(in-progress) and the drafts v2-carry-forward, v2-visual-loop. Nothing closes a v2 flow yet (D2), so
this was done by hand.

## Ordering constraints

- W1 before W4: v2 must stop calling v1 before v1 is deleted.
- W4's text removal before W6's renames: the new names collide with the old commands.
- W6 is the last harness milestone and runs from a fresh session: it renames the engine running
  the plan, and a running session never reloads `SKILL.md` or agent bodies.
- Install the renamed binary and migrate every repo's stores in one window (Beyond this repo).
- tomlctl's ledger facade and glimpse's ledger views change together (W7 with W8).
- `docs/plans/` with the `plan-corpus` wiring; `v1_category` code with its 31 files; the shared
  block edits with the hash repin.

## Decisions (accepted 2026-12-14)

All accepted as recommended; D25 as amended in settled decision 9.

| # | Decision | Accepted |
|---|---|---|
| D1 | Execution record and `PROGRESS-LOG.md` in v2 | Drop entirely: approve step 6, `plan open` seeding, `flow record`, the snapshot `record` field, glimpse's header |
| D2 | What closes a flow; fate of `review`/`complete` statuses | `/implement`'s report step closes the flow once every milestone is committed, through a tomlctl verb that warns on open findings and backlog claims; drop the `review` status |
| D3 | v1 fields in v2 `tasks.toml` (`[policy]`, `plan_path`, `last_import_refs`, markdown row fields) | Strip in this migration; also rename `[[checkpoints]]` to `[[milestones]]` while every store is being rewritten anyway |
| D4 | New store and run-dir names | `.claude/flows/<slug>/review.toml`, `.claude/review/<scope>.toml` (not `.claude/reviews/`, v1's ledger dir), `.review-runs/`, `.implement-runs/` |
| D5 | `flow-bootstrap` | Cut: no ad hoc value, a Haiku spawn around one `flow resolve` |
| D6 | Generic `items` writers and `array-append` (no surviving caller; `items list/get` stay) | Cut with the ledgers, retiring the dedup fingerprint |
| D7 | `inputs.toml` review/optimise/plan-review ledger kinds | Drop; route requests about findings through glimpse's finding triage (D23) |
| D8 | `/backlog` promotion | Drop seed flows; "plan this" names `/plan --from <ids>`; `--to` takes a flow slug or `external:` |
| D9 | v1 baselines in `measurement.md` | Cut; re-derive thresholds once five v2 runs exist |
| D10 | `plan-structure` lens left with only `goal-coverage` | Fold `goal-coverage` into another plan lens, cut the lens |
| D11 | `flow-contract-vet-research` (only `/test-bootstrap` left; its ledger write is already broken) | Fold into `test-bootstrap.md` |
| D12 | `testing-discipline` (two packages left) | Cut |
| D13 | Engine commits and the atomicity split offer | Engines emit a renamed token and skip the offer |
| D14 | `/review-plan` as a command | Keep, for post-approval reviews |
| D15 | Findings still `exported` | Mark `dismissed` |
| D16 | `jiggly-exploring-robin` F30 and F8 | File to the backlog before the flow goes |
| D17 | Close the 16 finished v2 flows here | Yes, once D2's closer exists |
| D18 | v2 flow slugs containing `v2` | Keep: historical names, ~200 backlog references |
| D19 | `docs/plans/v2-planning.md` (cited as authoritative) and `review-system-v2.md` | Move both to `docs/design/` |
| D20 | Link tooling | One `scripts/link-claude.sh` built from the repo tree with dangling-link pruning; drop the PowerShell twin |
| D21 | Workflow names | Match the commands: `plan-review` becomes `review-plan`, the rest drop `-v2` |
| D22 | `claude/themes/kanso-zen.json` | Move into `themes/claude/` |
| D23 | glimpse shape | One Findings tab with a family facet; triage writes directly through CAS-guarded facades (as backlog does); live run view inside the flow's task view with a drain key; G2 layout stands; flow-less review stores listed in the selector; drop `--once --ledger` |
| D24 | How lumina is archived | A separate archive repo built with `git subtree split` (keeps its history), then delete here; alternatively an annotated tag on the last commit that holds it |
| D25 | v1 flows and v1 data in the other seven repos (7 still in progress) | Discard with the same rule as here; every non-v2 flow counts as closed, the 7 in-progress ones included, and nothing is finished first |
