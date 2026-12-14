# Survey 1 — commands, skills, `.claude/` config

Scope: `claude/commands/`, `claude/skills/` (every file), `.claude/skills/`, `.claude/rules/`, `.claude/review-lenses/`, `.claude/gates.toml`, `.claude/commit-conventions.toml`. 221 files.

Verdicts: **CUT** (file goes), **REVISE** (stays, concrete edits), **RENAME** (path/name changes; content edits limited to the global rename sweep in §0), **KEEP** (no change). A file can be RENAME + REVISE; it is counted once, under REVISE, when it needs edits beyond the sweep.

Counts: CUT 31 · REVISE 108 · RENAME 32 · KEEP 50 (221 files). REVISE includes the 26 lenses whose only edit is dropping `v1_category`.

---

## 0. Global rename sweep (applies to every surviving file below)

Do the v1-meaning removals in §2 **before** running the rename sweep. After the rename, `/implement`, `/review`, `/optimise`, `/review-plan` name the v2 commands, so any leftover v1-meaning text (e.g. `measurement.md:111-112` "`/review` + `/review-apply` 401k tokens", `commit-conventions/SKILL.md:15,37-45` "`/implement` Phase 2 step 5") silently changes meaning instead of reading as dead.

| Token | Becomes | Notes |
|---|---|---|
| `/plan-v2`, `/implement-v2`, `/review-v2`, `/optimise-v2`, `/review-plan-v2`, `/apply-v2` | `/plan`, `/implement`, `/review`, `/optimise`, `/review-plan`, `/apply` | command files renamed to match |
| `plan-v2-engine`, `implement-v2-engine`, `review-v2-engine`, `apply-v2-engine` | `plan-engine`, `implement-engine`, `review-engine`, `apply-engine` | dir + `name:` frontmatter. `plan-engine` also names `tomlctl/references/plan-engine.md` (different thing, readable but worth knowing) |
| `review-v2-method`, `review-v2-lenses` | `review-method`, `review-lenses` | `review-lenses` matches the project-layer dir `.claude/review-lenses/` by name; that is consistent, not a clash |
| `v2-dialogue` | `dialogue` | |
| Workflows `implement-v2-milestone`, `implement-v2-visual`, `plan-v2-investigate`, `plan-v2-prove`, `plan-v2-review`, `review-v2-pipeline` | drop `-v2` | referenced from carriers' pre-flight and engine prose |
| `.claude/flows/<slug>/review-v2.toml`, `.claude/review-v2/<scope>.toml` | `review.toml`, `.claude/review/<scope>.toml` | `.claude/review/` vs the v1 `.claude/reviews/` is one letter apart; delete the v1 dir in the data migration so the two never coexist |
| `.review-v2-runs/`, `.implement-v2-runs/` | `.review-runs/`, `.implement-runs/` | |
| `review run start --command review-v2\|optimise-v2\|review-plan-v2` | `review\|optimise\|review-plan` | stored in every run row; migrate data (cross-area) |
| `scripts/link-v2-review.{ps1,sh}` | e.g. `scripts/link-claude.{ps1,sh}` | named in `apply-v2.md:36`, `implement-v2.md:33` |
| "v2 plan", "v2 flow", "v2 review store", "a v2 worker", "v2 engine", "Review v2 method", "Implement v2 engine", "v2 dialogue" | "plan", "flow", "review store", ... | prose; every `## v2 flow` heading in the lens checks becomes the body (see §2) |
| `v2_ref` | removed, not renamed | it is a field on v1 ledger rows; it dies with `sync-v1`/`export-v1` |

Files counted RENAME below carry only these tokens (or none and only move with their directory).

---

## 1. Summary table

### claude/commands/

| Path | Verdict | Reason |
|---|---|---|
| `plan-new.md` | CUT | v1 planner; `/plan-v2` supersedes |
| `plan-update.md` | CUT | v1 plan-document maintenance; **its `complete` op is the only flow closer — see §3 rework R4** |
| `implement.md` | CUT | v1 executor |
| `review.md` | CUT | v1 review |
| `review-apply.md` | CUT | v1 ledger apply |
| `optimise.md` | CUT | v1 perf review |
| `optimise-apply.md` | CUT | v1 ledger apply |
| `review-plan.md` | CUT | v1 plan review; `review-plan-v2.md:153` reads its Step 4 merge — goes with markdown mode |
| `tdd.md` | CUT | user decision |
| `plan-v2.md` | REVISE + RENAME → `plan.md` | v1 contrast lines, envelope note |
| `implement-v2.md` | REVISE + RENAME → `implement.md` | v1 contrast lines |
| `review-v2.md` | REVISE + RENAME → `review.md` | envelope binding with v1 name, flow-context skill |
| `optimise-v2.md` | REVISE + RENAME → `optimise.md` | envelope binding with v1 name, plan `bench:` key |
| `review-plan-v2.md` | REVISE + RENAME → `review-plan.md` | markdown mode removed (~60% of file) |
| `apply-v2.md` | REVISE + RENAME → `apply.md` | v1-flow refusal line, link-script name |
| `backlog.md` | REVISE | seed flow + `/plan-new --backlog`, plansDirectory, `tasks render`/import-plan adopt path |
| `commit.md` | REVISE | execution-record warning, `/implement` suggestion, sentinel note |
| `test-bootstrap.md` | REVISE | lifecycle sentence, `/optimise` brief analogy, vet_events with no ledger |
| `backlog-clear.md` | KEEP | no v1 reference |

### claude/skills/ — flow-contract-*

| Path | Verdict | Reason |
|---|---|---|
| `flow-contract-apply-constraints/SKILL.md` | CUT | v1 apply flows only |
| `flow-contract-apply-dependency-sort/SKILL.md` | CUT | v1 apply flows; `items clusters` |
| `flow-contract-apply-pipeline/SKILL.md` + `references/{agent-prompt-contract,dispatch-discipline,final-summary,pre-analysis,verification}.md` | CUT (6 files) | v1 apply pipeline |
| `flow-contract-apply-rollback-protocol/SKILL.md` | CUT | v1 apply rollback, `[[rollback_events]]` |
| `flow-contract-apply-vet-implement-lite/SKILL.md` | CUT | v1 apply vet |
| `flow-contract-execution-record-schema/SKILL.md` | CUT | execution record |
| `flow-contract-flow-context/SKILL.md` | CUT | flow-bootstrap envelope; v2 review stage 0 must be re-plumbed (§3 R1) |
| `flow-contract-ledger-disposition-sweep/SKILL.md` | CUT | v1 ledgers |
| `flow-contract-ledger-schema/SKILL.md` | CUT | v1 ledgers |
| `flow-contract-plan-output-format/SKILL.md` + `references/acceptance-probing.md` | CUT (2 files) | markdown plan format; consumers `format-contract` (CUT), `two-control-probe` (REVISE), `documentation-conventions` (REVISE), `review-plan-v2` merge (removed) |
| `flow-contract-plan-restructure/SKILL.md` | CUT | `/plan-update reformat` |
| `flow-contract-plansdirectory-prompt/SKILL.md` | CUT | plansDirectory |
| `flow-contract-reconciler/SKILL.md` | CUT | execution-record writers |
| `flow-contract-showcase-bundle/SKILL.md` | RENAME → `test-bootstrap-showcase` | content clean; only the name is wrong |
| `flow-contract-task-store/SKILL.md` | REVISE + RENAME → `task-store` | ~half the file is import/render/plan-document/execution-record |
| `flow-contract-user-inputs/SKILL.md` | REVISE + RENAME → `user-inputs` | carrier table names only v1 carriers for 3 of 5 ledgers |
| `flow-contract-vet-research/SKILL.md` | REVISE + RENAME → `research-vet` (or fold into test-bootstrap) | ledger vet_events, `items sweep`, `/review` interim checkpoint |

### claude/skills/ — v2 engines and catalogue

| Path | Verdict | Reason |
|---|---|---|
| `apply-v2-engine/SKILL.md` | REVISE + RENAME | v1-flow refusal, v1-carrier warning, stale verification-agent claim |
| `implement-v2-engine/SKILL.md` | REVISE + RENAME | line 99 v1 disclaimer; flow never closed (R4) |
| `implement-v2-engine/references/{apply-rows,drain-leftovers,drain,finish,finish-reentry,gate-fix,gate,questions,reentry,replan,report,requests,run-milestone,visual}.md` | RENAME (14) | tokens only (`.implement-v2-runs`, `/implement-v2`, `v2-dialogue`, `flow-contract-user-inputs`) |
| `plan-v2-engine/SKILL.md` | REVISE + RENAME | v1/v2 `plan_path` discriminator, approve.md summary line |
| `plan-v2-engine/references/approve.md` | REVISE | v1-carrier warning, `flow record` + `render-progress-log` |
| `plan-v2-engine/references/write-and-prove.md` | REVISE | "the v1 fields" |
| `plan-v2-engine/scripts/fanout-check.sh` | REVISE | v1-flow comment |
| `plan-v2-engine/references/{open-and-challenge,cold-read,elaborate,prove,ui-layout}.md`, `scripts/fanout-check.test.sh` | RENAME (6) | tokens only |
| `review-v2-engine/SKILL.md` | REVISE + RENAME | stage 0 steps 3, 4, 6; markdown-mode family delta; "as v1 derives it" |
| `review-v2-engine/references/measurement.md` | REVISE | v1 baselines, sync-v1, export outcomes, seeded checks pick v1 items |
| `review-v2-engine/references/plan-flow.md` | REVISE | markdown-mode framing, envelope slug, sync-v1 skip |
| `review-v2-engine/references/survey.md` | REVISE | flow-mode caveat, store-check/format-contract/break-set rows |
| `review-v2-engine/references/triage-and-close.md` | REVISE | merge-offer paragraph, v1-flow apply refusal |
| `review-v2-engine/references/agent-waves.md` | REVISE | `plan:` line for markdown plans |
| `review-v2-engine/references/compose.md` | REVISE | `v1_category` binding, checkpoint-marker wording |
| `review-v2-engine/references/plan-flow-after.md` | RENAME | tokens only |
| `review-v2-lenses/SKILL.md` | REVISE + RENAME | `v1_category`, v1 rejection clusters, lumina mapping |
| `review-v2-lenses/vocabulary.toml` | REVISE | markdown-only concerns `approver-sections`, `format-conformance`, `execution-policy` |
| `review-v2-lenses/checks/format-contract.md` | CUT | only ever "not run: v2 flow" once markdown mode is gone |
| `review-v2-lenses/checks/break-set-baseline.md` | CUT | flow mode always resolves `none — v2 flow carries no predicted break sets` |
| `review-v2-lenses/checks/{store-check,two-control-probe,falsifiability,acceptance-contradiction}.md` | REVISE (4) | markdown body goes; `## v2 flow` section becomes the check |
| `review-v2-lenses/checks/{lint-baseline,profile-baseline}.md` | REVISE (2) | `plan:` discover rung reads `## Verification Commands` |
| `review-v2-lenses/checks/{dev-server-probe,ui-capture}.md` | KEEP (2) | |
| `review-v2-lenses/lenses/` — 26 code/perf lenses carrying `v1_category` (`algorithm, architecture, concurrency, correctness, data-access, data-shape, diagnostics-dx, doc-consolidation, doc-drift, domain-model, duplication, external-validity, hygiene, idioms, intent-fidelity, interaction, io-process, memory-runtime, ripple, security, seams, synthesis, test-gaps, test-pruning, type-design, ui-visual`) | REVISE (26) | drop the `v1_category` frontmatter key; `ripple`/`test-gaps` also have markdown plan-family edit forms |
| `review-v2-lenses/lenses/{plan-structure,plan-risk,plan-premortem,plan-executor,plan-grounding,plan-dependencies,feasibility}.md` | REVISE (7) | written for markdown plans; `plan-structure` loses 3 of 4 concerns |
| `review-v2-lenses/lenses/contrarian.md` | KEEP | |
| `review-v2-lenses/methods/{dry-run,sweep,trace,history-idiom}.md` | REVISE (4) | markdown preamble list (dry-run); "the v1 form of this procedure" (others) |
| `review-v2-lenses/methods/{measure,steelman}.md` | KEEP (2) | |
| `review-v2-lenses/facets/tokio.md` | REVISE | "the v1 async and concurrency agent" |
| `review-v2-lenses/facets/{dapper-sql,dotnet,efcore,react,rust,sqlx,typescript,vue,claude-harness}.md` | KEEP (9) | `rust.md:39` "config or ledger struct" is generic |
| `review-v2-method/SKILL.md` | REVISE + RENAME | `#### Markdown mode`, "v1's top drop class" |
| `review-v2-method/references/finding-kinds.md` | REVISE | markdown plan-family example |
| `review-v2-method/references/plan-records.md` | REVISE | becomes the native plan vocabulary; drop translation framing |
| `review-v2-method/references/verifying.md` | RENAME | tokens only |
| `v2-dialogue/SKILL.md` | REVISE + RENAME → `dialogue` | name, "v2 engine", table row labels |
| `ui-capture/**` (17 files) | KEEP | no v1/v2 coupling |

### claude/skills/ — keepers

| Path | Verdict | Reason |
|---|---|---|
| `.gitkeep` | KEEP | |
| `backlog-capture/SKILL.md` | REVISE | seed flows + `/plan-new --backlog`, apply-constraints FILE-BUDGET, lumina examples |
| `backlog-clear/SKILL.md` | REVISE | line 27 lumina analogy |
| `commit-conventions/SKILL.md` | REVISE | `/implement` sentinel carve-out no v2 engine emits |
| `commit-conventions/references/generation-runbook.md` | REVISE | lines 10, 14 `/implement` batch checkpoints |
| `commit-conventions/references/{detection,examples,pr-descriptions}.md`, `templates/commit-conventions.toml.example` | KEEP (4) | |
| `documentation-conventions/SKILL.md` | REVISE | description points plans at `flow-contract-plan-output-format` |
| `documentation-conventions/references/fact-ownership.md` | REVISE | line 23 "ledger or execution record" |
| `documentation-conventions/templates/documentation-conventions.toml.example` | REVISE | line 62 opt-out `docs/plans/**` |
| `documentation-conventions/references/{adr-admission,deletion-pass,language-cores,stage-and-density}.md` | KEEP (4) | |
| `research-methods/SKILL.md` | REVISE | ledger dedupe wording |
| `research-methods/references/codebase-review.md` | REVISE | "Deduplicate against the ledger", `items list <ledger>` |
| `research-methods/references/{browser-observation,scholarly-sources,supply-chain-intel,web-doc-research}.md` | KEEP (4) | `v1` hits are OSV/S2 API paths |
| `test-author/SKILL.md` | REVISE | `/tdd`, `/plan-new` plan `## Verification Commands`, `/implement` |
| `tomlctl/SKILL.md` | REVISE | quick-ref rows and canon for cut verbs; v1 command list |
| `tomlctl/references/flow.md` | REVISE | `flow record`, `render-progress-log`, `envelope build` sections; init/doctor |
| `tomlctl/references/write.md` | REVISE | ledger recipes, `items` writers, dedup, sweep-update, rollback_events |
| `tomlctl/references/query.md` | REVISE | find-duplicates, orphans, items sweep, items clusters |
| `tomlctl/references/tasks.md` | REVISE | `render`, `train`, import-only check classes, header |
| `tomlctl/references/tasks-write.md` | REVISE | `import-plan`, unlock/relock-import-fields |
| `tomlctl/references/tasks-store.md` | REVISE | plan_path, last_import_refs, import_overrides, heading ref rule, record in snapshot |
| `tomlctl/references/review.md` | REVISE | `sync-v1`, export links, markdown plan fields, `--outcomes`, `v1_category` |
| `tomlctl/references/review-dispositions.md` | REVISE | `export-v1` section, markdown mode |
| `tomlctl/references/review-apply.md` | REVISE | selection rule defined by reference to `export-v1` |
| `tomlctl/references/agents.md` | REVISE | ledger attribution section |
| `tomlctl/references/inputs.md` | REVISE | `review`/`optimise`/`plan-review` ledger values |
| `tomlctl/references/backlog.md` | REVISE | plan-path promote target, lumina examples |
| `tomlctl/references/backlog-reconcile.md` | REVISE | `render_needed` duty |
| `tomlctl/references/{backlog-edit,backlog-recipes}.md` | REVISE (2) | lumina example paths (cosmetic) |
| `tomlctl/references/output-options.md` | REVISE | ledger examples, `tasks train`, `flow record`, `export-v1` rows |
| `tomlctl/references/capabilities.md` | REVISE | `flow_record`/`tasks_train` features |
| `tomlctl/references/plan.md` | REVISE | `plan open` seeds `execution-record.toml`; "v1 flow stays v1"; approve note |
| `tomlctl/references/gate.md` | REVISE | line 4 "a v1 carrier" |
| `tomlctl/references/{review-runs,plan-engine,plan-progress,plan-probes,plan-store,plan-run,plan-request,plan-milestone,plan-task-check}.md` | RENAME (9) | tokens only |
| `tomlctl/references/{backlog-queue,gates-config,generated}.md` | KEEP (3) | |

### .claude/

| Path | Verdict | Reason |
|---|---|---|
| `.claude/skills/testing-discipline/SKILL.md` | REVISE | `/tdd` section, `/plan-new`, sub-flow/fingerprint |
| `.claude/skills/adopt-flow-registry/SKILL.md` | CUT | migrates from the pre-registry `active-flow` file to `flow init --plan <md>` (v1 shape) |
| `.claude/rules/documentation.md` | KEEP | |
| `.claude/review-lenses/config.toml` | KEEP | `harness-gates` check stays valid |
| `.claude/gates.toml` | REVISE | `plan-corpus` gate (import-plan corpus), `verify-plan-story-blocks` (lumina plugin) |
| `.claude/commit-conventions.toml` | REVISE | `lumina-story-blocks` scope, `flow` scope comment |

---

## 2. Per-file change lists (REVISE items)

### claude/commands/plan-v2.md → plan.md
- `:10` delete "`/plan-new` is unchanged and stays available beside this command." Keep the first sentence minus "v2".
- `:28` "This carrier builds no flow envelope: ..." — the envelope no longer exists anywhere; delete the paragraph (it only explains why it differs from v1).
- `:2`, `:6`, `:8` titles/description: drop "v2".
- `:3` argument-hint unchanged.

### claude/commands/implement-v2.md → implement.md
- `:10` delete "`/implement` is unchanged and still runs v1 plans; it cannot run a v2 one, and this command cannot run a v1 one."
- `:22` delete "This carrier builds no flow envelope: ..." (same reason as plan).
- `:33` `verification` is required at pre-flight but only the visual capture dispatches it (`implement-v2-engine/SKILL.md:30`, `references/visual.md:47`); move its check beside `ui-inspector`'s UI-milestone check, or keep and say why.
- `:32`, `:33` Workflow / link-script renames.

### claude/commands/review-v2.md → review.md
- `:12` delete "`/review` is unchanged and stays available beside this command. ... writes no v1 ledger." Keep "skips the user-inputs sweep" only if R6 decides v2 review keeps skipping it.
- `:22` delete the `Envelope --command | review (the envelope builder knows only the v1 names)` binding row.
- `:33` step 3 "Invoke the `flow-contract-flow-context` skill at stage 0 and build the envelope ..." → replace with the new stage-0 flow resolution (R1).

### claude/commands/optimise-v2.md → optimise.md
- `:19` delete the `envelope --command (stage 0) | optimise` row.
- `:24` replace "Then invoke the `flow-contract-flow-context` skill and build the envelope with `--command optimise`, adding `--path-arg` ... `--flow-override` ... Bind the store flag from the envelope, or derive `<scope>` by that skill's flow-less rule" with the R1 resolution. Note the flow-less `<scope>` rule is not in `flow-contract-flow-context` at all (it is in v1 `/review`/`flow-bootstrap`), so the reference is already dangling.
- `:49` "the bound plan's `bench:` key" → the R7 replacement (gates/`gates.toml`).

### claude/commands/review-plan-v2.md → review-plan.md
Flow mode becomes the only mode.
- `:2` description: drop "a merge offer into the plan, or".
- `:3` argument-hint: drop `[plan path or directory]`; the argument is a flow slug (`--flow <slug>` or positional).
- `:8` rewrite intro around flow records (no "merged into the plan").
- `:12` delete the two-modes paragraph.
- `:21-24` bindings: delete `envelope --command | review-plan`; scope row keeps only the flow-mode value.
- `:29` stage 0: replace `flow-contract-flow-context` + envelope with R1; "in either mode" goes.
- `:31-42` keep as the Stage 0 body; `:37` delete "skip both the engine's `review sync-v1` and step 3's import"; `:36` delete "skip the plans-directory prompt and plan resolution".
- `:40` the "path argument names a markdown plan" paragraph goes; replace with: an argument that names no flow with `plan.toml` stops with "no plan flow `<x>`".
- `:42` "with the import skip it implies" → delete.
- `:44-70` Markdown mode (plans directory, plan resolution, `tasks import-plan --reconcile-record`, `<parent>-tdd-<NNN>` skip): CUT.
- `:72-80` keep, drop "and the markdown-mode additions below". **`:79` says a fallback compose "keeps stage 3's floor, `plan-checks` cell and `plan-executor` rules" — those rules live in the markdown-mode `## Stage 3` section at `:90-94`. Move `:92-94` (floor lenses, `plan-checks` cell, `plan-executor` cells) into the flow-mode body before deleting the markdown sections**, and drop `:93` "It takes the place of v1's orchestrator-only checks".
- `:82-88` Stage 2 (markdown mode: `plan:` line, `store-check`/`format-contract`, break-set, `## Verification Commands` `transient:` keys): CUT.
- `:100` "the grammar's `export` does not apply" — the engine's triage grammar has no `export` verb any more (`triage-and-close.md` has no hit); delete.
- `:109-113` Stage 7 markdown mode: CUT.
- `:128-173` Stage 8 markdown mode and the whole merge offer (incl. `:153` "Read Step 4 of the v1 `/review-plan` command", `:153` `flow-contract-plan-output-format`, `:157` "v1's `P{n}`", `:158` `plan-review-findings.toml`, `:169` "v1's Step 0.7"): CUT.
- Flow-mode subheadings ("### Flow mode") collapse into their parent sections.

### claude/commands/apply-v2.md → apply.md
- `:10` delete "A review bound to a v1 flow has no apply path here; `/review-apply` and `/optimise-apply` are unchanged."
- `:10` "`/review-v2` and `/optimise-v2` write it" etc. → sweep.
- `:36` `verification` pre-flight requirement: same note as implement `:33`.

### claude/commands/backlog.md
- `:22` "dispatches no `flow-bootstrap`" — delete the clause.
- `:49` promote-answer validation: drop "or is a repo-relative path ... to an existing file under the plans directory (bound as `<plans_dir>` ...)". Target is a flow slug (or `external:`) only.
- `:84` "the flow slug or repo-relative plan path for `--to`" → flow slug.
- `:120-130` refusal handling: "**Bootstrap a seed flow** — a draft flow that holds the claim until `/plan-new --backlog` plans it" → R3. Likely replacement: "**Plan it now** — stop and name `/plan --from <ids>`", which promotes at `plan approve`.
- `:132-143` **Bootstrapping a seed flow** (stub plan markdown, `<plans_dir>`, `tomlctl json get .claude/settings.json plansDirectory`, `flow init --plan`): CUT (R3).
- `:155-168` `unlinked` adopt arm: `tasks render --check`, "`tasks import-plan` rebuilds them from the plan's `- **Backlog**:` bullets", "settling the drift is `/plan-update`'s job", `tasks render --slug`: rewrite for flows with no plan document — adopt writes `[[backlog_links]]` straight into `tasks.toml`, which is canonical, so the render/drift pre-check and the "survives only once rendered" warning go. Cross-check that `backlog reconcile --adopt` is allowed on an approved (`audit = true`) store (cross-area, tomlctl).
- `:188` "A re-promote is Step 2's promote, refusal handling and seed bootstrap included" → drop "and seed bootstrap".
- `:223` summary "any seed flows bootstrapped" → delete.
- `:32` version history sentence is fine; drop "0.6 / 0.10" archaeology optionally.

### claude/commands/commit.md
- `:29` drop "`/commit` never writes to `execution-record.toml`".
- `:40` sentinel note: depends on R5; if the sentinel is renamed or removed, update or delete.
- `:76-81` active-flow warning ("this commit will NOT appear in `execution-record.toml`. Consider `/implement`..."): there is no execution record. Either delete the warning and the Phase 1 `flow resolve` that feeds it (`:23-29`), or re-word to "an approved flow `<slug>` is running; milestone commits go through `/implement <slug>`". Recommend delete — v2 commits are stamped on task rows, and an ad hoc commit is not "missing" from anything.
- `:86` Notes bullet about execution-record: delete.

### claude/commands/test-bootstrap.md
- `:12` "carries no flow-context or execution-record contract, and does not participate in the `/plan-new` → `/implement` → `/review` lifecycle. Re-runs are gated by the `CLAUDE.md` marker block, not a flow ledger." → "is not flow-aware; re-runs are gated by the `CLAUDE.md` marker block."
- `:40` "the same role `/optimise`'s Focal Points Brief plays" → still true of v2 `/optimise` (it has a Focal Points Brief, `optimise-v2.md:62`), so keep after rename; no change needed beyond the sweep.
- `:77-79` vet pass: `flow-contract-vet-research` step 6 appends `[[vet_events]]` to `<ledger>`, but **test-bootstrap binds no ledger** — the write has no target today. Under R2: drop the `[[vet_events]]` write for test-bootstrap (keep the console line), and drop "the canonical `[[vet_events]]` field-flag `array-append` call" and `command: "test-bootstrap"` / `agent_index` wording at `:77`, `:79`.
- `:21`, `:53`, `:63`, `:99` skill name `flow-contract-showcase-bundle` → new name.

### claude/skills/flow-contract-task-store/SKILL.md → task-store
The store is now canonical for every flow, written only by verbs; there is no plan document, import or render.
- `:3` description: drop "the render contract and the renamed-heading trap".
- `:8` rewrite: drop "From `/plan-new` Phase 9 onward it is canonical and the plan document's ... sections are *rendered* from it — the same derive-don't-author pattern `PROGRESS-LOG.md` already follows."
- `:10` "the rules that bind all four carriers" → the engines.
- `:14-60` sample store: drop `plan_path`, `last_import_refs`, `[policy].origin`/`note`/`*_note`, `[[import_overrides]]`, `phase`/`phase_depth`/`heading_depth`; keep `[[file_notes]]`, `[[backlog_links]]`, and fold in the §1a side tables (`specs`, `milestones`, `changes`, `audit`, `id_high_water`).
- `:69` `schema_version` "`1` ... so a v1 store stays `1`" → whatever the single schema becomes (cross-area: tomlctl).
- `:74-75` `plan_path`, `last_import_refs` rows: CUT. `:76` `minted_refs` (exists only relative to imports): CUT.
- `:77-83` policy rows: decide whether v2 has a `[policy]` at all (v2 milestones carry `gates`, and the engine schedules by milestone). If v2 never reads `policy.*`, CUT them (cross-area).
- `:85-86` `[[import_overrides]]` row: CUT; `[[backlog_links]]` row: drop "Rebuilt whole at every import".
- `:89-92` owner column "the plan" / "Overwritten wholesale by every import" / "Preserved across every re-import" / `phase*` row: rewrite — owner is the `plan`/`tasks` verbs.
- `:98-100` back-compat notes for `origin`, `file_notes`, `*_note`: CUT.
- `:102-108` Backlog links via a markdown `- **Backlog**:` bullet: rewrite — links come from row keys `closes`/`refs` (`plan-v2-engine/references/write-and-prove.md:161,259`).
- `:110-155` §1a "The v2 additions": promote into §1 as plain schema; delete "so a store that holds none writes back byte-identical to a v1 store and every v1 rule above is unchanged", `:154` "A v1 store never gains the key", `:155` "v2 flows refuse `import-plan` and `render`".
- `:157-165` §2 ref rule: re-base on titles given to `tasks add`/`plan` verbs, not "its plan heading's title"; drop the "execution records already on disk carry `task_ref`s" rationale for underscores (keep the rule if refs must not change).
- `:171` drop the `--reconcile-record` promotion sentence.
- `:184` coupling/`Depends on` render paragraph: CUT.
- `:188-200` `import-plan` verb: CUT. `:210-235` keep `update`, drop §5a `--unlock-import-fields` entirely (`:218-233`) and the `[[import_overrides]]` mention in `:235`. `:237-239` `remove`: drop "`import-plan` keeps every row it stops producing" and "on a v1 flow" branches.
- `:285` keep `closure`; `train`/`batches`: keep only if a surviving engine uses them (none does — only this skill names `tasks train`/`tasks batches`; v2 commits use `plan emit commit-paths`). Cross-area decision.
- `:304-308` `render`: CUT. `:310` `snapshot`: drop "the commits and latest verification the execution record" (snapshot reads `execution-record.toml`; cross-area for glimpse).
- `:320-338` §6 target group and plan mode (`import-plan --plan ... --dry-run`, `plan_path` containment): CUT the plan-mode half.
- `:340-388` §7 classes: delete import-only classes (`checkpoint/marker-mismatch`, `plan/policy-absent`, `plan/effort-untagged`, `plan/heading-too-deep`, `plan/heading-anchor`, `plan/files-span-unclaimed`, `plan/files-malformed`, `plan/text-unstored`, `plan/no-tasks`, `plan/orphan-row`, `plan/override-held`, `plan/override-released`, `render/drift`); `:375` `backlog/claimed-elsewhere` "nor the store's `plan_path`" → slug only; `:388` drop `render --check` exit policy.
- `:390-402` §8 Render contract: CUT.
- `:404-408` §9 Auto-import and `/tdd` exemption: CUT.
- `:410-428` §10 ref-set diff gate: CUT.
- `:432-434` §11: drop `import-plan` and `render` from the orchestrator verbs; rewrite `:434` (orchestrator "appends the execution-record entry"; "the record's `task-completion` entries"). The v2-worker exception (`:436`) becomes the rule statement, not an exception to a v1 rule.
- `:440-458` §12 fetch by id: v2 dispatch fetches with `plan view --for worker`; keep `tasks show --with absent` only if a v2 engine uses it, else CUT (implement-v2 references never call `--with absent`).
- `:460-466` §13 "`/implement` halts ... `git revert` of the four carrier adoptions to fall back to the prose frontier": CUT or rewrite as a generic halt rule.
- `:481` recovery "delete it and re-run `import-plan --slug <slug> --reconcile-record`": **no longer possible — the store is the only copy of the plan.** Replace with "restore it from git (`git show HEAD:<path>`), or from the last flow-store commit".

### claude/skills/flow-contract-user-inputs/SKILL.md → user-inputs
- `:3`, `:116` "Step-0 input sweep an owning carrier runs" — after the cut, the only sweeping carrier is `/backlog`; `/implement`'s use is the `plan` question ledger, which is not swept.
- `:39`, `:172`, `inputs.md` examples: `ledger = "review"` / `"plan-review"` examples → backlog or plan.
- `:57` ledger enum `review`, `optimise`, `plan-review`: no carrier reads them any more (v2 review "skips the user-inputs sweep"). Decision R6: drop the three (tomlctl + glimpse write side, cross-area) or point them at the review store.
- `:120-125` carrier table: delete the `/review`, `/optimise`, `/review-plan` rows.
- `:130`, `:137`, `:146` examples with `--ledger review` / `--by review` → `backlog`.
- `:159` request handling: delete "`items apply` with `expect` ... for the review, optimise and plan-review ledgers (see the `flow-contract-ledger-schema` skill)".
- `:168` "`author` is the command name" fine; `:172` example `author":"review-plan","ledger":"plan-review"` → a `plan` ledger example.

### claude/skills/flow-contract-vet-research/SKILL.md → research-vet
Only `/test-bootstrap` consumes it (the lumina plugin consumers are cut).
- `:11` step 4: drop the `tomlctl items sweep <ledger> --ids` half ("once the checkpoint has written the item ... `unverified` anchors") and "interim checkpoint persists the finding"; keep the standalone `tomlctl sweep` re-run.
- `:13-23` step 6 `[[vet_events]]` append to `<ledger>` with `command=<review|optimise|review-plan|plan-new|plan-update|test-bootstrap>`, `--no-stamp` rationale about `/review` and `/optimise`, `flow-contract-ledger-schema` pointer: CUT (no ledger exists; test-bootstrap never bound one).
- `:10` "matching a `deferred` or `wontfix` / `wontapply` item" — ledger statuses; drop.
- Alternative: fold the remaining 6 steps into `test-bootstrap.md` and CUT the skill (single consumer). Open question Q8.

### claude/skills/apply-v2-engine/SKILL.md → apply-engine
- `:3` description: drop "and refusing a v1 flow".
- `:17` "The fix milestone's gates are commands for the execution engine's `verification` agent" — stale: gates run through `tomlctl gate run-list`, no agent (`implement-v2-engine/SKILL.md:30`). Rewrite.
- `:79` table row "refused, naming no `plan.toml`": drop the v1-flow branch ("it is a v1 flow ... `/review-apply` or `/optimise-apply` applies it after `review export-v1`"); a listed flow without `plan.toml` is now "a flow with no plan".
- `:219` "The record carries `agent=apply-v2`, and its summary reads `apply flow approved at <commit>`" — the `flow record` step goes with approve.md §6 (below).
- `:223`, `:248` "the v1-carrier warning": delete both.
- `:269` Out of scope "A v1 flow, its ledgers and `export-v1`": delete.

### claude/skills/implement-v2-engine/SKILL.md → implement-engine
- `:99` delete "It never touches `/implement`, the v1 implementer agents or a v1 plan."
- `:97` "Closing the flow. When every milestone is committed, the report says the flow's status is still to be moved; the engine does not move it." — with `/plan-update complete` gone nothing moves it (R4).
- Sweep: `:3,6,8,10,12,20,29,41,84,93,105`.

### claude/skills/plan-v2-engine/SKILL.md → plan-engine
- `:12` "A v2 plan has no plan document" → "A plan lives in ...".
- `:37` "a flow that `tomlctl flow list` lists with a `plan_path` under `docs/flows/`" and `:105` "Keep the rows whose `plan_path` is under `docs/flows/`": that qualifier exists to skip v1 flows; once v1 flows are migrated or deleted (cross-area), drop it, or switch to "a flow with `plan.toml`".
- `:75` drop "and the v1-carrier warning shown at the gate and repeated at the close".

### claude/skills/plan-v2-engine/references/approve.md
- `:106-108` "Then show what approving does to the v1 carriers" + the quoted warning block: CUT.
- `:209-221` §6 "Record the transition" (`tomlctl flow record --type status-transition`, `tomlctl flow render-progress-log`): CUT. `plan approve` already writes `context.toml` status; nothing reads the record.
- `:227` second-commit list: drop "and the record from step 6".
- `:239` "Print the v1-carrier warning from step 3 only when ...": CUT.
- `:211` "writes no execution-record entry" → delete clause.

### claude/skills/plan-v2-engine/references/write-and-prove.md
- `:161` "**A row** carries the v1 fields a worker and the scheduler read" → "the base fields".

### claude/skills/plan-v2-engine/scripts/fanout-check.sh
- `:57-58` comment "A v1 flow has no plan.toml, so `plan stage` fails for it and it counts as no open run" → "A flow with no plan.toml ...", or drop once no such flows exist.

### claude/skills/review-v2-engine/SKILL.md → review-engine
- `:3`, `:8` sweep.
- `:30` "`<scope>` derived as v1 derives it (path argument, feature name, branch, or `recent`)" — state the rule here; the v1 definition goes with the v1 commands and `flow-bootstrap`.
- `:34-41` `ledger:` line: keep the mechanism (agent attribution reads it), rename the path; the term "ledger" now names a review store — consider `store:` (cross-area: tomlctl agents attribution parser).
- `:49` `--flow <slug>` "passed to the envelope build as `--flow-override <slug>`" → R1.
- `:79` step 3 (flow-context skill, envelope with "the **v1 command name**", `envelope.ok`, bootstrap-summary line, `envelope.resolved.slug`): replace with R1.
- `:80-84` step 4 `review sync-v1`: CUT.
- `:93` step 6 (task-store auto-import, `tasks import-plan --dry-run`): CUT; plan family always goes to `references/plan-flow.md`.
- `:103` "the scope is the plan path in markdown mode and, in flow mode, ..." → flow-mode value only.
- `:170` agent total: drop `flow-bootstrap`.
- `:240` `/review-plan-v2` family delta: drop "plan resolution, the stage 0 task-store import, `STORE CHECK`, `FORMAT CONTRACT` and the `BREAK-SET BASELINE`, ... the merge offer in place of the apply hand-off. That is markdown mode. On a v2 flow (flow mode)," — keep only the flow-mode sentence.
- `:249` "the v1 baselines" → per measurement.md outcome.

### claude/skills/review-v2-engine/references/measurement.md
- `:3` "v2 is trialled in use rather than compared against v1 run for run" → reframe without v1.
- `:11` Signal "Apply outcomes ... through `v2_ref`": CUT. `:21` calibration "v1 wontfix reasons": drop. `:24` "`review sync-v1` runs at every run's stage 0": CUT. `:38` `--outcomes` vs `--apply` paragraph: keep `--apply` only. `:46` drop "v1 wontfix reasons". `:28-36` recipe: drop `--outcomes`.
- `:48-114` "v1 baselines" (computed from v1 ledgers with `tomlctl items list <ledger>`): Q4 — keep as frozen historical constants (drop the recompute commands at `:50-59` and "drift as v1 keeps running"), or CUT with the thresholds that use them.
- `:116-145` Thresholds: every row keyed to `v1_category` / v1 vet-drop / v1 context. If baselines stay frozen, re-key `:88`, `:105`, `:122` off `v1_category` (which goes with export-v1) onto a static lens→baseline map in this file.
- `:152-169` Seeded recall check: "Pick five v1 `fixed` items" from v1 ledgers — re-base on resolved v2 findings with a fix commit (`[[finding_links]]` give the commit).
- `:171-197` Seeded precision check: "v1 `verified-clean` items", "Delete ... every v1 ledger that carries a seed" — re-base on dismissed/refuted v2 findings.
- `:201-206` plan seeded recall: rename only.

### claude/skills/review-v2-engine/references/plan-flow.md
- `:3` "and in markdown mode otherwise ... Markdown mode is unchanged: the engine's stages and the carrier's merge offer, as written." → plan family is flow-only.
- `:7` "No task-store import runs ... `tasks import-plan` refuses a v2 flow" → delete the reason.
- `:10` "replaces the merge offer" → delete the contrast.
- `:41` "`/review-plan-v2` takes it from the envelope its engine stage 0 built" → R1.
- `:42` step 3 "Skip the engine's stage 0 steps 4 and 6" (sync-v1, import): delete once those steps are gone.

### claude/skills/review-v2-engine/references/survey.md
- `:12` flow-mode paragraph becomes the plan-family rule; drop "No task-store import runs, because ...".
- `:73` `store-check` row: "`tasks import-plan --dry-run` and `tasks check --plan`" → "`plan check` and `tasks check`".
- `:74` `format-contract` row: CUT. `:78` `break-set-baseline` row: CUT.
- `:116` `/review-plan-v2` baselines "`break-set-baseline` (a `none — <reason>` line in flow mode), plus ..." → "every project check for `plan`".

### claude/skills/review-v2-engine/references/triage-and-close.md
- `:204` "The plan family never hands off to apply: its eligible findings go through the carrier's merge offer instead ... In flow mode, on a v2 flow," → plan family always closes through `plan-flow.md`'s tiered apply; drop merge-offer and Discard wording.
- `:206` drop "A store bound to a v1 flow has no path through `/apply-v2`, which refuses it at its first step and names the route that applies it; say so when the bound flow has no `.claude/flows/<slug>/plan.toml`." Keep a reworded "a flow without `plan.toml` cannot take fix tasks" if flow-bound stores on plan-less flows can still exist.

### claude/skills/review-v2-engine/references/agent-waves.md
- `:105` delete `plan: <plan path — plan family on a markdown plan only>`.
- `:44-47` `ledger:` line rename (see SKILL `:34`).

### claude/skills/review-v2-engine/references/compose.md
- `:117` "binds each concern's content hash, path, methods and `v1_category`" → drop `v1_category`.
- `:80` "checkpoint-marker tasks first" — v1 markdown wording; v2 milestones have no markers → "each milestone's last task first" or drop.

### claude/skills/review-v2-lenses/SKILL.md → review-lenses
- `:3`, `:6`, `:8`, `:13` sweep.
- `:53` field table row `v1_category`: CUT. `:58` `v1_category` paragraph ("what `export-v1` writes as the v1 `category`"): CUT. `:230` "binds each concern's ... and `v1_category`": drop.
- `:65` "Seed it from the v1 rejection clusters (...)" → "Seed it from the standing rejection clusters (...)" — keep the list.
- `:263-276` `## lumina mapping`: CUT.

### claude/skills/review-v2-lenses/vocabulary.toml
- `:612-622` concerns `approver-sections` ("missing from a house-format plan"), `format-conformance` ("plan-format contract ... prose-format plans"), `execution-policy` ("Execution Policy fields"): CUT (owned only by `plan-structure`; markdown-only). Validator ties `owns` to Owns paragraphs, so edit with `plan-structure.md` in one commit.
- `:652` `rollback-adequacy` "declared checkpoint policy" → milestone commits.
- Check `checkpoint-coherence` (`:603`) wording "leave tasks outside every closure" still fits milestones.

### claude/skills/review-v2-lenses/checks/store-check.md
- `:14-24` markdown `## Runs` (import dry run, `--scope` form, never-run-render rules): CUT; `:26-37` `## v2 flow` becomes `## Runs`.
- `:35` "The `render/drift` and `plan/no-tasks` classes do not occur on a v2 flow" → delete.
- `:58-60`, `:66-67` class list and fence mapping: drop import-only and render classes; fence headings `plan check:` / `tasks check:` become the only form.
- `:44` "An `unrecognized subcommand` reason means the installed tomlctl predates the `tasks` group" fine.

### claude/skills/review-v2-lenses/checks/two-control-probe.md
- `:14-41` markdown `## Runs` (plan document, `## Success Criteria`, `## Verification Commands` `success:` keys, `acceptance-probing.md` from `flow-contract-plan-output-format`, probe batch): CUT. `:43-53` `## v2 flow` becomes `## Runs`.
- Keep the verdict table (`:24-29`) and pitfalls that `## v2 flow` step 4 (judging `writes_build = true` entries by reading) still needs, inlined since `acceptance-probing.md` is cut.
- `:57` fence mapping: drop `file` the plan path, `line`/`plan_section`, `anchor_old`; `:57` "Severity follows `/review-plan`'s verdict mapping" → "the mapping below". `:62`/`:63` "`success:` key" bullets: CUT.

### claude/skills/review-v2-lenses/checks/falsifiability.md
- `:14-40` markdown body: keep steps 1-2 as method but read from `spec.accept`; step 3's break-set preconditions read `break-set-baseline` logs — with that check CUT, judge statically against milestone `gates` (or drop step 3).
- `:42-50` `## v2 flow` folds in. `:53` mapping: drop `plan_section`/`anchor_old`/`success-criteria` symbol. `:55` "as `/review-plan` assigns" → drop attribution.

### claude/skills/review-v2-lenses/checks/acceptance-contradiction.md
- `:14-31` markdown body (`**Acceptance**`, `guard:` lines, `## Success Criteria`): fold into the `## v2 flow` record scan (`:33-40`).
- `:44` mapping: `plan_section`/`anchor_old` → `target`/`expect`/`new`. `:46` "as `/review-plan` assigns" → drop.

### claude/skills/review-v2-lenses/checks/lint-baseline.md, profile-baseline.md
- `lint-baseline.md:9`, `profile-baseline.md:9` discover rung `plan: the bound flow plan's ## Verification Commands lint:/bench: key` — no such section. Replace with R7 (`.claude/gates.toml` lint gate / bound flow's milestone `gates`) or drop the rung.

### claude/skills/review-v2-lenses/lenses/*.md — the 26 `v1_category` carriers
- Delete the `v1_category = ...` frontmatter line in each (`algorithm:11`, `architecture:11`, `concurrency:12`, `correctness:12`, `data-access:12`, `data-shape:11`, `diagnostics-dx:10`, `doc-consolidation:12`, `doc-drift:12`, `domain-model:12`, `duplication:10`, `external-validity:11`, `hygiene:12`, `idioms:11`, `intent-fidelity:11`, `interaction:11`, `io-process:12`, `memory-runtime:11`, `ripple:11`, `security:12`, `seams:11`, `synthesis:12`, `test-gaps:11`, `test-pruning:12`, `type-design:12`, `ui-visual:11`). Lands with the tomlctl catalogue schema change (cross-area); the key is optional so order is: tomlctl drops it from the schema/binding, then the files.
- `ripple.md:69`, `test-gaps.md:62` plan-family edit forms "`change` on the task text, with `plan_section`, `anchor_old` and `anchor_new`, adding ... to the task's Files line" → record targets (`task:<ref>.files`, `spec.accept[+]`). `test-gaps.md:43` "Success Criteria" → `brief#Success criteria`.
- `intent-fidelity.md:28` "runs only on a review bound to a v2 flow" → "bound to a flow with `plan.toml`".
- `hygiene.md:36` "a ticket, ledger or backlog id" — generic; optional.

### claude/skills/review-v2-lenses/lenses — plan family
Rewrite each in record vocabulary (the `plan-records.md` table becomes native). Specific anchors:
- `plan-structure.md:7` owns → `goal-coverage` only (or merge the lens into `plan-risk`/`plan-premortem`, Q5). `:22`, `:26` approver-sections / execution-policy paragraphs: CUT. `:30` "`FORMAT CONTRACT` is the only source ... `STORE CHECK` is ground truth for what the importer" → drop FORMAT CONTRACT. `:32` goals from "`## Context` and `## Summary`" → brief Intent/Success criteria. `:35`, `:38-40`, `:45`, `:47`, `:57-58`, `:64-65`, `:71-72`: CUT/rewrite (Summary/Success Criteria sections, Execution Policy, house-format, foreign-format, `**Status**` header).
- `plan-risk.md:16`, `:20`, `:30`, `:33`, `:57` "checkpoint policy" / "Execution Policy" / "checkpoint marker in the Execution Policy's checkpoint list" → milestone boundaries; `:37` "Check each After Merge bullet or `[[handover]]` row" → handover rows only; `:38` Summary → brief; `:55` edit form → targets.
- `plan-premortem.md:28`, `:32`, `:60` "Summary and Success Criteria" → brief; `:46` edit form → targets.
- `plan-executor.md:40` "the plan's `## Tasks` section, its Exploration or Research Notes" → what `plan view --for worker` withholds; `:46` "User Decisions, Approach or Execution Policy" → decisions/design/contracts; `:48` drop "approver sections, ... format and Execution Policy conformance"; `:57` edit form → targets; `:67` "the dependency graph" fine.
- `plan-grounding.md:57`, `plan-dependencies.md:49` (`Depends-on line`), `feasibility.md:48` edit forms → targets. `plan-dependencies.md:33-35` "With an Execution Policy present ... Without an Execution Policy, judge per dependency level, since every level is then a commit" → milestones are the commit unit; `:42` drop "Execution Policy fields as fields; plan-structure judges those".

### claude/skills/review-v2-lenses/methods/
- `dry-run.md:12` preamble list "Summary, Context, Scope, User Decisions, Approach, Success Criteria, Verification Commands, Execution Policy, Risks and After Merge" → `plan view --for worker` output; `:20` step 5 edit wording → targets.
- `sweep.md:8`, `trace.md:8`, `history-idiom.md:8` "holds the v1 form of this procedure; this entry is the one a v2 cell follows" → "is the agent-side form; this entry is the cell's".

### claude/skills/review-v2-lenses/facets/tokio.md
- `:25` "These carry the runtime specifics of the v1 async and concurrency agent" → drop the provenance sentence.

### claude/skills/review-v2-method/SKILL.md → review-method
- `:122-136` "in markdown mode otherwise" + `#### Markdown mode` (`plan_section`, `anchor_old`, `anchor_new` table): CUT. `:138-140` `#### Flow mode` becomes the plan-family rule; drop "`plan_section`, `anchor_old` and `anchor_new` are refused".
- `:152` "This was v1's top drop class" → drop the clause.

### claude/skills/review-v2-method/references/finding-kinds.md
- `:41-45` markdown plan-family example (`docs/plans/export.md`, `plan_section`, `anchor_old`): CUT; `:47` "On a v2 flow ... swaps" paragraph becomes the plan-family example intro.
- `:34` example "The v1 export endpoint" is invented example text; fine.

### claude/skills/review-v2-method/references/plan-records.md
- Title `:1` "Plan findings on a v2 flow" → "Plan findings".
- `:3` drop "A v2 plan has no single markdown file" framing; `:5` **Precedence** paragraph (lenses written for markdown): CUT once the lenses are rewritten.
- `:21-38` "Where each plan section lives" (markdown section → record): CUT once lenses speak records natively, or keep as a glossary for one release.
- `:109` "PRIOR on a v2 flow" → "PRIOR".

### claude/skills/v2-dialogue/SKILL.md → dialogue
- `:2-8` name/title/"every v2 orchestrator/engine". `:55-58` row labels `implement-v2`/`plan-v2`/`review-v2`/`apply-v2` → command names.

### claude/skills/backlog-capture/SKILL.md
- `:32` "an open item in a review or optimise ledger, a plan task, or a lumina work item" → "an open finding in a review store or a plan task".
- `:111`, `:158` `implement-deep.md`/`implement-lite.md` hold `cheap-in-file` / `## Cross-cut surfaces` — agents are kept, fine; but the routing table at `:143-156` was written for v1 apply/implement clusters.
- `:145-147` "`flow-contract-apply-constraints`' `FILE-BUDGET: <N | unlimited> for <ids>` header is the apply flows' existing form": CUT (skill cut).
- `:275-276` "For a flow that does not exist yet, bootstrap a seed flow (below)" and `:285-312` `### Seed flows` (stub plan markdown, `<!-- backlog-seed -->`, `<plans_dir>`, `flow init --plan`, "`/plan-new --backlog` lists the seeds"): CUT (R3).
- `:268-271` `--to` "must name an existing flow or plan" → flow.
- `:280` reconcile `--adopt` "links rows ... to the tasks whose prose names their id" fine.
- `:333`, `:359`, `:431` lumina example paths/flows → neutral examples; `:359` example also has `"origin":"implement"` (v1 command name) → `"origin":"implement"` is still valid after rename but means v2 now; fine.

### claude/skills/backlog-clear/SKILL.md
- `:27-28` "That mirrors how lumina handles worktrees: ..." → drop the analogy (lumina discarded).

### claude/skills/commit-conventions/SKILL.md
- `:3` description "notably `/implement` Phase 2 step 5 git checkpoint" → the v2 engines' milestone/flow-store commits.
- `:15` trigger "The orchestrator is in `/implement` Phase 2 step 5 about to commit a batch" → rewrite.
- `:37-45` `/implement` carve-out with sentinel `IMPLEMENT-AUTOCOMMIT: phase-2-step-5`: **no v2 engine emits it** (`rg` finds it only in v1 `implement.md:168,197` and `commit.md:40`), so today every implement-v2/plan-v2/apply-v2 commit runs the mandatory atomicity gate and may offer a split on a milestone commit. R5.
- `:137` checklist "or the `/implement` sentinel applied" → per R5.

### claude/skills/commit-conventions/references/generation-runbook.md
- `:10` "multi-commit flow (`/implement` commits once per batch checkpoint)" → "two commits per milestone".
- `:14` "`/commit` or `/implement`" fine after rename.

### claude/skills/documentation-conventions/SKILL.md
- `:3` description "Not for ... plan documents (use `flow-contract-plan-output-format`)" → "Not for commit messages (use `commit-conventions`) or plans (use `/plan`)".

### claude/skills/documentation-conventions/references/fact-ownership.md
- `:23` "Task / run state | The ledger or execution record" → "The flow's task and plan stores".

### claude/skills/documentation-conventions/templates/documentation-conventions.toml.example
- `:62` `paths = ["docs/plans/**", ...]` → `docs/flows/**` (or keep as a generic example for other repos; it is a template).

### claude/skills/research-methods/SKILL.md
- `:12` "a class the vet pass drops" — fine (vet survives in test-bootstrap); `:18` "An item already in the ledger as open, deferred or wontfix" → "already in the review store or backlog as open, deferred or dismissed"; `:24` "any plan, ADR or ledger the prompt names" → "plan, ADR or findings store".

### claude/skills/research-methods/references/codebase-review.md
- `:46` heading "Deduplicate against tooling and against the ledger" and `:49` `tomlctl items list <ledger> --where status=open` → the store the prompt names (`tomlctl review list --status open ...` for a review store, `backlog list`), or drop the ledger half.
- `:38` "`Instances` line ... `sweep`" — v1 ledger field names (`instances`, `sweep`); research agents return prose findings ad hoc; keep only if the research-agent return template still has those fields (cross-area: agents).

### claude/skills/test-author/SKILL.md
- `:8` "Composable by `/tdd`'s RED phase; equally usable standalone" → "usable standalone".
- `:20` "(that is the user's job, or `/implement`'s verification phase)" → "or the milestone gate".
- `:29` precedence step 2 "Parent flow's plan-file `## Verification Commands` block ... inside a `/plan-new` flow, read `context.toml.plan_path`, re-parse the plan markdown" → replace with `.claude/gates.toml` test gate or the bound flow's milestone `gates`, or drop the step (renumber 3-5, and `:33` "no plan-file Verification Commands").
- `:70` "or to `/implement`'s verification phase" → gate.
- `:382` "the user (or a downstream automation lik[e] ...)" — check the rest of the sentence for `/implement`/`/tdd`.

### claude/skills/tomlctl/SKILL.md
- `:3` description: drop "ledgers, execution records"; "review-v2 stores" → "review stores".
- `:10` command list `/plan-new`, `/implement`, `/plan-update`, `/review`, `/optimise`, `/review-apply`, `/optimise-apply` → the six commands; drop "`items sweep` / `items clusters` re-run a ledger's stored patterns and batch its items for the apply flow".
- `:14` "the review / optimise ledgers, `plan-review-findings.toml`, ... (`rollback_events`, task-completion records)" → current stores.
- Quick reference: `:22-25` `items add`/`add-many`/`apply` with `--id-prefix R` (ledger ids) — keep only if the generic `items` writers survive (Q7); `:26` `flow record`: CUT; `:28` `tasks train`: CUT if the verb goes; `:29-32` ledger examples → generic file; `:34-35` `items sweep`, `items clusters`: CUT; `:49-50` flow-bootstrap/`flow envelope build`: CUT; `:52` `flow ensure-artifact`: CUT; `:53` `flow find-plans`: CUT; `:54` `flow init` "(context.toml + execution-record.toml + active entry)" → drop execution-record, and v2 creates flows through `plan open`; `:57` `flow stale` (only flow-bootstrap used it): CUT; `:58` `render-progress-log`: CUT; `:59` `tasks import-plan`: CUT; `:60` drop `batches`, `render` (and `train`); `:62` drop `sync-v1`, `export-v1`.
- `:70` flow-bootstrap entrypoint paragraph: CUT.
- `:78-79` query/write reference descriptions: drop ledger-only verbs; `:86-88` tasks refs: drop `render`, `import-plan`, "`ref` derivation"; `:105` "`triage` and `export-v1`" → `triage`.
- Canon: `:132` verb-owned stores list drop `execution-record.toml`, rename review stores; `:136` "**Execution records**: written only through `tomlctl flow record`": CUT; `:137` ids `--id-prefix` (ledgers) per Q7; `:139` "**Commits**: grouped by `tomlctl tasks train`" → `plan emit commit-paths`.
- `:169` "flow/ledger files"; `:173` `dedup_id` (ledger fingerprint) per Q7; `:174` "unknown status → treat as in-progress" / "unknown category" (v1 carrier rules): CUT.

### claude/skills/tomlctl/references/flow.md
- `:3-11` intro: drop `flow record`, `render-progress-log`, `envelope build`, `find-plans`, `ensure-artifact`, `stale`.
- `:13-29` contents: drop those entries.
- `:31-98` verify-integrity matrix: drop rows for ledgers/`items sweep|clusters`/`flow record`/`render-progress-log`/`tasks render|train|batches`/`review sync-v1|export-v1`; `:27` `tasks snapshot` drop `execution-record.toml`.
- `:107-116` sidecar examples use `ledger.toml` → a store name.
- `:166-172` bundle sentence: drop `flow record`, `render-progress-log`, `envelope build`.
- `:175-198` `flow init`: "created" list drops `execution-record.toml`; decide whether `flow init --plan` still exists at all (v2 opens flows with `plan open`; backlog seed flows used `flow init`; adopt-flow-registry is cut). Cross-area.
- `:229-238` doctor `--fix`: `artifacts-tasks-backfill` is a legacy-context repair; doctor's v1 checks (`tasks-exists` gated on `## Tasks`, `tasks-counters` joining the execution record, artifacts `review_ledger` ...) need a v2-only check set (cross-area).
- `:247` `flow list` sample `plan_path":"docs/plans/<slug>.md"` → `docs/flows/<slug>/brief.md`.
- `:262-344` `flow record`: CUT. `:346-363` `render-progress-log`: CUT. `:365-389` `envelope build`: CUT.
- `:413-450` `blocks verify`: KEEP if `scripts/verify-shared-blocks.sh` keeps carriers (implement-lite/deep share blocks; cross-area).

### claude/skills/tomlctl/references/write.md
- `:35-70` recipes: `1.` task-completion `flow record` (`:38-46`): CUT; `2.`, `3.`, `5.` ledger `R` items, `4.` count open items — per Q7, re-base on a generic file or cut; `6.` context update keep.
- `:76-108` auto-create examples `review-ledger.toml`: re-base.
- `:178-346` `items add|add-many|update|remove|apply|next-id`: per Q7.
- `:348-366` `array-append` "`[[rollback_events]]` (written by the `/review-apply` / `/optimise-apply` rollback protocol)": rewrite example or CUT with Q7.
- `:367-378` `items backfill-dedup-id`: CUT. `:380-392` `items sweep --update`: CUT. `:526-543` dedup fingerprint contract: CUT.
- `:469-492` owned stores: drop `execution-record.toml`, rename review stores.
- `:149` MSYS example `--set summary=/implement …` fine.

### claude/skills/tomlctl/references/query.md
- `:63-66` strict-read "ledger hasn't been bootstrapped" → generic.
- `:72-222` `items list`/`items get`: KEEP (v2 reads `plan.toml` arrays and agents use them); re-base `R1` ledger examples.
- `:240-258` `items find-duplicates` (`review-ledger.toml` vs `optimise-findings.toml`): CUT. `:260-280` `items orphans`: CUT.
- `:282-289` "Sweep and cluster" intro; `:367-460` `items sweep`: CUT; `:462-524` `items clusters`: CUT. `:290-366` standalone `sweep`: KEEP (used by research-methods, review sweeper, plan agents).

### claude/skills/tomlctl/references/tasks.md
- `:7-9` "the rules binding `/plan-new`, `/implement`, `/review-plan` and `/plan-update` are the `flow-contract-task-store` skill's job" → engines / `task-store`.
- `:20`, `:22`, `:27`, `:34`, `:40-41` contents and verb lists: drop `train`, `render`, `import-plan`, `batches` (if cut).
- `:250-270` `tasks train`: CUT (cross-area). `:307-316` `check --plan` render-drift flag: CUT. `:327-371` `tasks render`: CUT.
- `:384-394` snapshot companions/envelope: drop `execution-record.toml`, `plan_path`, `flow_status`?, `record` key (glimpse reads it; cross-area).
- `:405-412` plan mode `import-plan --plan --dry-run`: CUT; `:412` "exactly as `flow render-progress-log` resolves" → reword.
- `:421-449` check classes: drop import-only rows (`:428`, `:434-441`, `:443-445`), `:448` `plan_path` comparison.
- `:454` "on a v1 flow `tasks remove` leaves links in place until the next import": CUT. `:474` "`/review-plan` keeps its own Files-line closure sub-check as prose": CUT. `:484` drop `plan/policy-absent`, `plan/no-tasks`, `render/drift`.

### claude/skills/tomlctl/references/tasks-write.md
- `:7-8` skill name. `:12`, `:25-82` `tasks import-plan`: CUT.
- `:195-269` `update`: drop `--unlock-import-fields` / `--relock-import-fields` (`:228`, `:239`, `:251-253`), `:259`, `:269` `--reconcile-record` adoption remarks.
- `:302-333` `remove`: drop "`import-plan` keeps every row it stops producing", "On a v1 flow ... until the next import", "a v1 store gains no bytes".

### claude/skills/tomlctl/references/tasks-store.md
- `:7` skill name; `:24` "re-render is a clean diff" → drop.
- `:32-33` `plan_path`, `last_import_refs`: CUT. `:67`, `:78` v1-flow branches: CUT. `:186-187` "so a v1 store round-trips byte-identical ... `import-plan` and `render` refuse it": CUT.
- `:207` "subcommands hardcode the review/optimise ledger schema and emit garbage against this one" — refers to `items find-duplicates`/`orphans`; delete with them.
- `:226` `--reconcile-record` matcher: CUT. `:247` drop `render` from capped verbs.
- `:266-305` snapshot companions: drop `execution-record.toml`, `plan_path`, `record` (+ `:291`, `:298` record entries).
- `:336-337` "`render` owns three sections and preserves every other byte": CUT.
- Ref derivation section (headings): re-base on titles.

### claude/skills/tomlctl/references/review.md
- `:12` contents `sync-v1`: CUT; `:17` "`triage`, `export-v1`" → `triage`.
- `:26-30` verb lists: drop `sync-v1`, `export-v1`.
- `:66` sample cell `bound = [ { ..., v1_category = "quality" } ]`: drop key. `:219` "`v1_category`" in `plan --ndjson`: drop.
- `:108` **Link fields** `exported_as`, `export_ledger` (+ `exported` status everywhere in the status vocabulary): CUT (cross-area: data migration of rows at `exported`).
- `:128-131` "plan family, markdown mode | `plan_section` ... `anchor_old`, `anchor_new`" row and the mode-dependent requirement: CUT.
- `:174-185` `review sync-v1`: CUT.
- `:475` stats `outcomes`, `:495` `--outcomes`: CUT; `:479` calibration "v1 wontfix reasons": drop.
- `:504` export-v1 pointer: CUT.
- Store path names (sweep).

### claude/skills/tomlctl/references/review-dispositions.md
- `:3`, `:8` drop "and exporting code and perf findings to a v1 ledger", `export-v1`.
- `:12` "otherwise it is in **markdown mode**": CUT.
- `:107-130` `### tomlctl review export-v1`: CUT.

### claude/skills/tomlctl/references/review-apply.md
- `:17` "instead of a v1 ledger" → drop contrast.
- `:21` "a v1 flow is refused, naming `export-v1`" → "a flow without `plan.toml` is refused".
- `:23` **Selection** "`export-v1`'s rule, run over the `code` and `perf` families: ..." — `schedule`'s selection rule is defined by reference to the verb being cut. Inline the full rule here (refused classes, `--all` holding back test removals and `plausible` cleanup, `effort = large`).

### claude/skills/tomlctl/references/agents.md
- `:37`, `:328-347` "Ledger attribution": rewrite for the review store line (`review.toml` after rename); `<ledger>` "is `review-ledger`, `optimise-findings` or `plan-review-findings`. The lens agents of `/review`, `/optimise` and `/review-plan` carry the path only; apply implementers append ` items: ` ... `R`, `O` or `P`" — none survive. Confirm the parser accepts the v2 store name today (the doc does not list `review-v2`), and the `items:` suffix has no v2 writer (cross-area: tomlctl `agents`).
- `:229` `item_ids` "ledger item ids" → finding ids, or drop with the suffix.
- `:278` "which review, optimise, plan-review and apply dispatches carry" → review dispatches.

### claude/skills/tomlctl/references/inputs.md
- `:6` skill name. `:49-51`, `:72-74` examples `--ledger review|optimise`; `:58` enum; `:194`, `:210` `ledger = "plan-review"` — per R6.

### claude/skills/tomlctl/references/backlog.md
- `:258` `--to` "slug or plan path"; `:280-290` resolution order step 3 "a plan path some flow's `plan_path` binds" — keep only if `--to docs/flows/<slug>/brief.md` is wanted; recommend slug + external only (cross-area).
- Lumina examples `:51`, `:125`, `:127`, `:176`, `:180`, `:190`, `:303`, `:334-336` → neutral paths (cosmetic, but the area `lumina/server/...` will not exist).

### claude/skills/tomlctl/references/backlog-reconcile.md
- `:27-31` "The link is the store's `[[backlog_links]]` side table, rebuilt from each task's `- **Backlog**:` plan bullet on import ... rows stored under either the slug or a plan path join" → links are row keys; plan path per backlog.md decision.
- `:55-62` "**`render_needed` is a duty**" + `tasks render --check` recipe: CUT; and the `render_needed` output key (cross-area).

### claude/skills/tomlctl/references/backlog-edit.md, backlog-recipes.md
- `backlog-edit.md:38`, `backlog-recipes.md:49` lumina example paths → neutral.

### claude/skills/tomlctl/references/output-options.md
- `:34-43` `items get ledger.toml R22`, `items orphans ledger.toml` examples → surviving verbs/files.
- `:82` `tasks train` row; `:84` `flow record --ndjson` row: CUT. `:99` `review export-v1` in the single-object list: drop.

### claude/skills/tomlctl/references/capabilities.md
- `:51` `flow_record` / `tasks_train` row: CUT with the verbs. `:54` "the v2 review store" rename. Any `review_*` feature tied to export/sync (check the full table for `review_export`, `review_sync`, `dedup`, `items_sweep`, `items_clusters`, `envelope`): CUT with the verbs (cross-area: the `capabilities` feature list in tomlctl).

### claude/skills/tomlctl/references/plan.md
- `:59` "and a v1 flow stays v1": delete.
- `:81-83` "A flow with a `plan.toml` refuses `tasks import-plan` and `tasks render`, since it has no plan document" → delete.
- `:114` "because seeding `plan.toml` would stop a v1 flow importing or rendering its plan" → reword (`plan_path` other than its brief is refused) or drop the check.
- `:122` `plan open` "created" includes `execution-record.toml` — **`plan open` still seeds a v1 execution record** (cross-area: tomlctl `plan open` / `flow init`).
- `:474` "appends no execution-record entry": delete.

### claude/skills/tomlctl/references/gate.md
- `:4-5` "so a v1 carrier can call it as well as a v2 one" → delete; also "shared by the orchestrator and the `verification` agent" — the v2 gate uses no agent; check.

### claude/skills/tomlctl/references/{review-runs,plan-engine,plan-progress,plan-probes,plan-store,plan-run,plan-request,plan-milestone,plan-task-check}.md (RENAME)
- `review-runs.md:31,37,43` `--command review-v2|optimise-v2|review-plan-v2`; `plan-progress.md:15,69`, `plan-request.md:97-117`, `plan-run.md:39-43,203`, `plan-task-check.md:33` `.implement-v2-runs`; `plan-store.md:63` `workflow = "plan-v2-investigate"`; `plan-engine.md:476` "porcelain v1" is git's format, leave it.

### .claude/skills/testing-discipline/SKILL.md
- `:3` description: two packages; drop "/tdd ... inside a /plan-new flow" and "the sub-flow / fingerprint anti-cheat mechanics".
- `:8` "three composable packages ... `/tdd` once per feature" → two.
- `:14-16` `## /tdd` section: CUT.
- `:20` `test-author` "Composed by `/tdd`'s RED phase" and precedence step (2) "parent flow's plan-file `## Verification Commands` block": mirror test-author's revision.
- Consider whether a two-entry skill still earns its place (Q9).

### .claude/gates.toml
- `:54-57` `plan-corpus` gate (`tasks_corpus --ignored`, dry-run imports every plan under `docs/plans/`): CUT with import-plan (cross-area: `scripts/gate-stamp.sh` step table, `.githooks/pre-commit`, `tomlctl/tests/tasks_corpus.rs`).
- `:59-61` `verify-(shared|plan-story)-blocks` → `verify-shared-blocks` only (the plan-story verifier gates the cut `lumina-story-blocks` plugin; cross-area: scripts).
- `:1-2` header comment "the steps of scripts/gate-stamp.sh and the two hook verifiers" → one verifier.
- `:46-50` dispatch-tests paths: keep `claude/workflows/**`; nothing else changes.

### .claude/commit-conventions.toml
- `:33`, `:36` scope `lumina-story-blocks`: CUT. `:20-27`, `:36` `lumina`, `web`, `lumina-web`: CUT if the lumina crate goes too (Q1).
- `:30` "`claude/commands/ + flow-contract skills + .claude/flows/` → flow" → "`claude/commands/`, the engine skills and `.claude/flows/`".
- No `glimpse`, `xtask` or `statusline` scope exists — unrelated to this cut, but worth noting while editing.

---

## 3. v2-side rework the cut forces

**R1. Stage 0 without the envelope** (`review-v2-engine/SKILL.md:79`, `review-v2.md:22,33`, `optimise-v2.md:19,24`, `review-plan-v2.md:22,29`, `plan-flow.md:41`). What the envelope supplied: the flow slug (`flow resolve` over `--flow-override`, `--path-arg`s, branch, worktree), `stale`, `doctor.ok`, and for flow-less runs nothing (`<scope>` was derived by the carrier). Replacement: one direct call, `tomlctl flow resolve [--flow <slug>] [--path <p>]... --branch "$(git branch --show-current)"` (as `/commit` already does), bind `resolved.slug`, and state the flow-less `<scope>` rule in the engine (today it says "as v1 derives it" and points at nothing). Doctor: decide whether the review needs it at all (`plan-v2` already runs `flow doctor --slug`). Drop the bootstrap-summary line or keep a one-line "flow: <slug> | none". `flow-bootstrap` then has no caller (see cross-area).

**R2. `[[vet_events]]` has no home.** v1 wrote vet events into ledgers; test-bootstrap binds none, so its write is already broken. Drop the durable write; keep the console line.

**R3. `/backlog` promote-to-plan path.** Seed flows (stub markdown + `flow init --plan` + `/plan-new --backlog`) and promote-to-plan-path both die. v2 already promotes at `plan approve` for rows whose task `closes` an item (`approve.md:136-139,205`). Proposed: `/backlog` promote offers (a) an existing flow (draft or running), (b) external, (c) "plan it": leave open and name `/plan --from <ids>`. The `unlinked` adopt arm loses its render/drift guard because `tasks.toml` is canonical.

**R4. Nothing closes a flow.** `/plan-update complete` was the only writer of `status = "complete"` (`plan-update.md:108-120`), with its open-findings gate. `implement-v2-engine/SKILL.md:97` and `apply-v2-engine/SKILL.md:270` both say "the flow's status is still to be moved; the engine does not move it". After the cut every v2 flow stays `in-progress` forever and keeps matching `flow resolve` for `/review` and `/optimise`. Needs a closer: a final step in `/implement` once every milestone is committed, `/plan <slug> --close`, or a tomlctl verb with the open-findings/backlog gate.

**R5. commit-conventions sentinel.** The `/implement` carve-out is keyed to a token only v1 emits. Either the v2 engines emit a renamed token (e.g. `IMPLEMENT-AUTOCOMMIT: milestone`) before each engine commit, or the carve-out goes and milestone commits face the atomicity gate.

**R6. `inputs.toml` review ledgers.** The `review`, `optimise`, `plan-review` ledger kinds have no reader after the cut (v2 review skips the sweep). Either drop them (tomlctl enum, glimpse Inbox targets) or teach the v2 review stage 0 to sweep requests/notes against `review.toml` findings.

**R7. Where a lint/bench baseline comes from for a flow.** `lint-baseline`/`profile-baseline` first rung and `optimise-v2.md:49` read the plan's `## Verification Commands`. Replace with `.claude/gates.toml` entries / the bound flow's milestone `gates`, or drop the rung.

**R8. Plan family is flow-only.** `format-contract` and `break-set-baseline` go; `store-check`, `two-control-probe`, `falsifiability`, `acceptance-contradiction` collapse onto their `## v2 flow` sections; the 7 plan lenses and `dry-run` are rewritten in record vocabulary; `plan-records.md`'s markdown→record table stops being a translation layer; `plan-structure` loses 3 of 4 concerns. The `plan_section`/`anchor_old`/`anchor_new` fields leave the store schema (cross-area).

**R9. Measurement without v1.** v1 baselines, `--outcomes`, `sync-v1`, the seeded checks' v1 seed source.

**R10. `review apply`'s scheduling rule is defined by `export-v1`'s** (`review-apply.md:23`); inline it before cutting `export-v1`.

**R11. Task-store recovery.** `flow-contract-task-store/SKILL.md:481` recovers a damaged store by re-importing the plan; with no plan document the store is the only copy. Recovery becomes git.

---

## 4. Cross-area notes (not surveyed here)

- **claude/agents/flow-bootstrap.md** — after R1 no caller remains (`tomlctl/SKILL.md:49,70` and the v1 carriers were its consumers). Its job is one `flow resolve` + `flow doctor` call; little ad hoc value — CUT candidate. `review-v2-engine/SKILL.md:170` counts it in the agent total.
- **claude/agents** `implement-lite/deep` hold the `cheap-in-file` and `## Cross-cut surfaces` halves `backlog-capture` relies on; `research-*` return `Instances`/`sweep` fields `codebase-review.md:38` documents. `verification` is required by implement/apply pre-flight but only used by the UI capture and review baselines.
- **tomlctl source** — verbs whose only callers are cut: `flow record`, `flow render-progress-log`, `flow envelope build`, `flow ensure-artifact`, `flow find-plans`, `flow stale`, `tasks import-plan`, `tasks render`, `tasks check --plan`, `tasks train`, `tasks batches`, `items sweep`, `items clusters`, `items find-duplicates`, `items orphans`, `items backfill-dedup-id`, `review sync-v1`, `review export-v1`, `review stats --outcomes`; fields `v1_category`, `exported_as`, `export_ledger`, `exported` status, `plan_section`/`anchor_old`/`anchor_new`, task-store `plan_path`/`last_import_refs`/`minted_refs`/`import_overrides`/`policy.origin`/`phase*`, `backlog reconcile` `render_needed`; `plan open` and `flow init` still seed `execution-record.toml` (`plan.md:122`); `tasks snapshot` reads the execution record; `flow doctor` checks are v1-shaped; `inputs` ledger enum; `agents` ledger-line parser; `capabilities` feature names; `backlog triage --to <plan path>`. Dispatch tests (`tomlctl/src/cli/dispatch/tests/skills.rs`, `finding_classes.rs`) hard-code many cut skill names and `flow-contract-plan-output-format`; `tomlctl/tests/tasks_corpus.rs` is the import-plan corpus.
- **glimpse** — reads `execution-record.toml` via `tasks snapshot` `record`; `glimpse/src/view/items.rs` names `flow-contract-apply*`; Inbox writes `review`/`optimise`/`plan-review` input targets; README/CLAUDE.md cite `flow-contract-user-inputs`.
- **scripts/** — `gate-stamp.sh` `plan-corpus` step; `verify-plan-story-blocks.sh` (lumina plugin); `shared-blocks.toml` carriers; `link-v2-review.{ps1,sh}` rename and entry list.
- **Workflows** — `claude/workflows/*` names lose `-v2`; `review-v2.js` writes `ledger_line`.
- **Repo docs/data** — root `CLAUDE.md` sections "Review v2", "Planning v2", "Implement v2", "Apply v2", "Task store", "Flow registry & plansDirectory" (incl. `adopt-flow-registry` pointer), "Testing discipline" (`/tdd`), Build discipline's flow list (`/optimise-apply`, `/review-apply`, `/tdd`), "Build & test" (`render-progress-log`, `tasks_corpus`); `.claude/settings.json` `plansDirectory`; `.claude/flows/*` v1 artefacts; `.claude/reviews/`, `.claude/optimise-findings/`, `.claude/plan-review-findings/`; `docs/plans/`.

---

## 5. Open questions for the user

1. **The lumina crate.** "Old lumina is discarded" — the `lumina-story-blocks` plugin and v1 flows for sure; does `lumina/` itself (and the `lumina`, `web`, `lumina-web` commit scopes) go too?
2. **Closing a flow (R4).** Which closer: an automatic last step of `/implement` once every milestone is committed, an explicit `/plan <slug> --close`, or a tomlctl verb run from the `/implement` report? Should it keep v1's "open findings / open backlog claims" warn gate?
3. **`/backlog` promotion (R3).** Drop seed flows outright and route "plan this" to `/plan --from <ids>`? And should `--to` still accept a plan path, or flow slugs and `external:` only?
4. **Measurement baselines (R9).** Keep the v1 numbers in `measurement.md` as frozen historical constants (so the thresholds still mean something), or cut the baseline section and re-derive thresholds from v2 runs once five exist?
5. **`plan-structure` lens.** With `approver-sections`, `format-conformance` and `execution-policy` gone it owns only `goal-coverage`. Keep it as a one-concern lens, or move `goal-coverage` into `plan-premortem`/`plan-risk` and cut the lens?
6. **User inputs for review (R6).** Drop the `review`/`optimise`/`plan-review` input ledgers, or make the v2 review stage 0 sweep requests and notes against its findings?
7. **Generic `items` writers.** No surviving carrier calls `items add|add-many|update|remove|apply|next-id`, `array-append` (only the vet-research skill, which R2 removes) or `set`; `items list/get` and `json get` stay used. Keep the writers as general TOML tooling, or cut them with the ledgers (which also retires the dedup fingerprint)?
8. **`flow-contract-vet-research`.** After R2 its only consumer is `/test-bootstrap`. Rename it (`research-vet`) or fold its six steps into `test-bootstrap.md`?
9. **`testing-discipline`.** With `/tdd` gone it describes two packages that already describe themselves. Keep as a two-entry overview, or cut?
10. **commit-conventions carve-out (R5).** Should engine commits (milestone work + flow-store commits, plan approval commits) skip the atomicity split offer via a renamed sentinel, or face the gate like any commit?
11. **`/review-plan` as a command.** With markdown mode gone it reviews a flow's records, which `/plan <slug> --review` also does before approval. Keep `/review-plan` for post-approval reviews, or fold it into `/plan`?
