# Plan input: harness consolidation

Hand-off from the 2026-12-14 survey session to a fresh `/plan-v2` session. Read
[README.md](README.md) first: settled decisions, the accepted D1–D25, the workstreams W1–W9 and the
ordering constraints. The five `survey-*.md` appendices hold the file-by-file verdicts with line
anchors; treat their line numbers as of 2026-12-14 and re-anchor before relying on them.

## Two plans, in order

**Plan A, `harness-consolidation`.** W1–W7 and W9: decouple v2 from v1, close out the data, archive
lumina, cut the v1 harness, make the kept agents standalone, rename everything off `v2` with the
store migration, prune tomlctl, rewrite the docs. It also cuts glimpse's v1 code (ledger tabs,
execution record, checkpoint verdicts, `[policy]` display, v1 inputs targets), because tomlctl's
ledger facade and glimpse's ledger views must change together. glimpse is left building and
working, without a findings view, until Plan B.

Start it with:

```
/plan-v2 harness-consolidation --depth deep Consolidate the harness onto the v2 set as the only harness, per docs/ideas/consolidation/plan-input.md and README.md there: every decision in README.md is settled, so plan from it rather than reopening it.
```

**Plan B, `glimpse-modernisation`.** W8's build half, written against Plan A's final names: the
review-store read facade and the Findings surface, triage writes with apply picks, the live
milestone and gate view, the full "needs you" list, the G2 Plan tab and the unmodelled plan
records, the milestone row, visual-pass notes, the saved-state migration. D23 settles its shape;
its UI milestones need layout options shown and picked in Design, as the engine's
`references/ui-layout.md` requires. Start it after Plan A's rename lands.

## Intent for Plan A (draft for the brief)

The v2 set is the only harness, under plain names, with nothing of v1 left in code, docs, data or
the config dir, in this repo and in the seven others that use the flow system.

Success criteria to propose:
- No file under `claude/`, `scripts/`, `.githooks/`, `tomlctl/`, `glimpse/` or any CLAUDE.md names a
  v1 command, a cut skill, a v1 store, or a `-v2` name, apart from historical flow slugs (D18); a
  `rg` sweep proves it.
- `tomlctl capabilities` lists no cut verb; the workspace builds, clippy is clean and the full
  tomlctl and glimpse suites and the Workflow tests pass.
- Every review store and task store in the eight repos opens under the new names with
  `--verify-integrity`.
- `~/.claude/{commands,skills,agents,workflows}` holds no dangling link and no v1 entry; a fresh
  session lists `/plan`, `/implement`, `/review`, `/optimise`, `/review-plan`, `/apply`.
- lumina exists only in its archive (D24).
- A v2 flow closes through the D2 closer, and the review commands no longer resolve closed flows.

## Risks the plan has to design around

- **It edits the engine that runs it.** `/implement-v2` snapshots engine references for a
  self-editing milestone, but not `SKILL.md` or agent bodies, and a running session never reloads
  either. Put the rename last (README ordering constraints) and run it from a fresh session; check
  each earlier milestone against the snapshot rule in `implement-v2-engine`'s `run-milestone.md`.
- **The binary is machine-wide.** Reinstalling tomlctl mid-plan changes every repo at once. The
  store-rename milestone must ship the migration tool with the binary and migrate all eight repos
  in the same window; it must also migrate Plan A's own flow stores, which the running engine
  reads. Check no other repo has an open v2 run first (`tomlctl plan run` state per flow).
- **Carrier pre-flights.** `/plan-v2` and `/implement-v2` require capability names at pre-flight
  (`claude/commands/*.md` step 3). The survey found no cut feature among them; re-check before each
  milestone that removes features.
- **Gates.** The pre-commit hook's cargo steps and `gate-stamp.sh` steps change under the plan
  (`plan-corpus` goes); the shared-block hash in `cli/dispatch/tests/skills.rs` must be repinned
  in the commit that edits the block.
- **Other repos' working trees.** The 2026-12-14 closures in reportdesignkit, partnerhub_pages and
  advantage-portal-feeds are uncommitted there; tieout and csharp-print-runtime had uncommitted flow
  files of their own that day. Migration commits in those repos need the user, one repo at a time.
- **Task shape.** The user prefers many small, file-disjoint tasks (about 3 files each) and splitting
  a large file first when it would serialise several tasks; the pool now has no size cap, so width
  is free.

## Calls still to make during planning

These are design calls inside the accepted decisions; ask them, don't assume:
- The D2 closer's exact form: the verb's name and flags, and where in `/implement`'s report it runs.
- The migration tool's form for eight repos: one repo-agnostic script run per repo, or a short-lived
  tomlctl verb (S3 §6 argues for the script for one repo; eight repos and a machine-wide binary may
  change that).
- Whether `[[checkpoints]]` → `[[milestones]]` (D3) lands in the same migration as the store rename
  or as its own schema milestone.
- The archive repo's location and name (D24).
