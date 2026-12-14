# harness-consolidation

## Intent

The v2 set is the only harness, under plain names, with nothing of v1 left in code, docs, data or
the Claude config dir. dev-tools is consolidated by this plan. Every other repo that uses the flow
system is brought across by one migration call the user runs over a folder, at a quiet moment of
their choosing, before they use the new binary in those repos.

Plan A of two (`docs/ideas/consolidation/plan-input.md`): it covers workstreams W1–W7 and W9 of
`docs/ideas/consolidation/README.md`, plus glimpse's v1 cut. Every decision in that README (settled
decisions 1–10, D1–D25 as accepted, D25 as amended) is settled input, not open for re-decision.

## Non-goals

- Plan B (`glimpse-modernisation`): glimpse's Findings surface, triage writes, live milestone view,
  "needs you" list, G2 Plan tab. glimpse here only loses its v1 code and is left building and
  working, without a findings view.
- Running the migration in the other repos, or committing there. The user does that.
- Finishing, porting or rescuing any v1 flow, here or elsewhere (D25).
- Renaming historical flow slugs that contain `v2` (README D18).
- New v2 features beyond what the decisions require (the D2 closer and the migration call).
- Any compatibility reader, fallback or shim for v1 or for the old v2 names.

## Scope budget

All work in dev-tools. Roughly 8–10 milestones were budgeted; the plan holds six, which the
ordering constraints need and the user kept after review (each milestone stays one gate and one
replan point), as many tasks as the work needs, about three files
a task, kept file-disjoint (split a large file first where it would serialise tasks). In the other
repos, nothing beyond the migration call this plan ships.

## Success criteria

- No file under `claude/`, `scripts/`, `.githooks/`, `tomlctl/`, `glimpse/` or any CLAUDE.md names
  a v1-only command (`/plan-new`, `/plan-update`, `/review-apply`, `/optimise-apply`, `/tdd`), v1 vocabulary attached to `/implement`, `/review`, `/optimise` or `/review-plan`, a cut skill, a v1 store, or a `-v2` name, apart from historical flow slugs; an `rg`
  sweep proves it.
- `tomlctl capabilities` lists no cut verb; the workspace builds, clippy is clean, and the full
  tomlctl and glimpse suites and the Workflow tests pass.
- One migration call given a folder finds every repo under it that uses the flow system. Without
  `--apply` it reports, per repo, what it would discard and rename and anything blocking it (an open
  v2 run, a dirty flow store). With `--apply` it first copies each repo's flow data (`.claude/flows/`,
  the registry, backlog and inputs stores) to a timestamped backup it names in the report, then
  discards that repo's v1 flows and v1 data by D25's rule and migrates its v2 stores to the new names
  and schema, skipping blocked repos and saying why. The user commits in each repo.
- After migration, every review store and task store in the repo opens under the new names with
  `--verify-integrity`. A repo not yet migrated is refused by the new binary with one error that
  names the migration call. Nothing reads the old names.
- Until the final rename milestone lands, every installed binary and linked command keeps v2 work in
  the other repos running unchanged. Every breaking change to a v2 store, name, verb or flag lands with the
  rename, behind the migration call.
- `~/.claude/{commands,skills,agents,workflows}` holds no dangling link and no v1 entry. A fresh
  session lists `/plan`, `/implement`, `/review`, `/optimise`, `/review-plan` and `/apply`.
- lumina exists only in its archive (D24).
- A v2 flow closes through the D2 closer, offered (never run unasked) at the end of every implement
  or apply run that leaves each of its milestones committed, and the review commands no longer
  resolve closed flows implicitly; an explicit slug still reaches one.
- The drafts `v2-carry-forward` and `v2-visual-loop` are migrated and stay drafts.
- dev-tools' finished v2 flows (v2-run-loop, v2-verify-early, v2-soak-fixes, tomlctl-audit-fixes) are closed through the D2 closer (README D17), so no implicit flow resolve binds them.

## Background

- Inputs: `docs/ideas/consolidation/README.md` (decisions, workstreams, ordering constraints),
  `plan-input.md` (Plan A's scope and risks) and the five `survey-*.md` appendices (file-by-file
  verdicts with line anchors as of 2026-12-14; re-anchor before relying on them).
- Repos using the flow system, all under `~/dev/`: dev-tools, advantage-portal-feeds,
  my-advantage-tech, partnerhub_pages, reportdesignkit, strapi-server, tieout, tradewinds-portal
  (flows git-ignored there). Three of them hold today's flow closures uncommitted.
- The plan edits the engine that runs it. A running session never reloads `SKILL.md` or agent
  bodies, so the rename goes last and runs from a fresh session (README ordering constraints).
- The `tomlctl` binary and the config-dir links are machine-wide.
- dev-tools' in-progress v2 flows (v2-run-loop, v2-verify-early, v2-soak-fixes,
  tomlctl-audit-fixes) have every milestone done; they are among the finished flows README decision D17 closes once
  the closer exists.
- Calls the plan input leaves to planning, for Surface: the D2 closer's verb and where `/implement`'s
  report runs it; the migration call's form (S3 §6 argued for a one-repo script, before the
  folder-wide call and the binary's refusal were decided); whether `[[checkpoints]]` →
  `[[milestones]]` (D3) rides the same migration; the lumina archive repo's location and name (D24).

## Unknowns

- migration-inventory: What must the folder-wide migration discard and rewrite in one repo (every v1 path under README D25, every v2 store, run dir and sidecar renamed by README D4, every in-store reference to an old name such as `[[runs]].command` and `[[finding_links]].store`, README D3's field strips and `[[checkpoints]]`→`[[milestones]]`), how does it tell a flow-using repo and a blocked one, and at which tomlctl open sites would the new binary detect an unmigrated repo to refuse it?
- flow-closer: How does a v2 flow's lifecycle run today in tomlctl and the implement-v2 engine (statuses and who writes them, the registry, where the milestone-close report runs, how open findings and backlog claims on a flow are found), so the D2 closer can be specified as a verb and a report step, and the review commands can stop resolving closed flows?
- engine-self-edit: Which files does a running `/implement-v2` session read during a milestone (carrier, `SKILL.md`, references, agents, Workflow scripts, the installed tomlctl), what does `run-milestone.md`'s self-edit snapshot rule cover, and what does that force on the order and content of milestones that edit those files?
- v2-uses-of-cuts: For each piece W1, W4 and W7 remove (verbs, capabilities, skills, agents, store fields), what in the v2 set, glimpse or the hooks still calls, reads or requires it, carrier `--require` capability lists included, so each removal lands after its last caller goes and never breaks v2 use in another repo before the rename?
- gate-pins: Which tests, hooks and gate steps pin names, hashes or files this plan cuts or renames (the `cli::dispatch::tests` gates such as `skills.rs`, `lint.rs`, `finding_classes.rs`, `command_lint`, `.githooks/pre-commit`, `scripts/gate-stamp.sh`, `.claude/gates.toml`, `scripts/shared-blocks.toml`, the Workflow tests), and which edits must share a commit as a result?
- hot-files: Which files would several workstreams' tasks edit at once (large tomlctl modules, root CLAUDE.md, the engine skills and their references, glimpse modules), and which should be split first so tasks stay file-disjoint at about three files each?
