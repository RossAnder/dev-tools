# Survey 2: agents, Workflows, plugins, scripts, hooks and infra

Scope: `claude/agents/*.md`, `claude/workflows/**`, `claude/plugins/**`, `claude/themes/`, `scripts/**`, `.githooks/`, `.git-blame-ignore-revs`, `.claude/settings.json` (+ `.claude/gates.toml`, which the scripts drive), `config/`, `xtask/`, `statusline/`, `herdr-tools/`, `themes/`, root `.gitignore` / `.gitattributes` / `.mcp.json`, and the Claude config dir (`~/.claude`). Read-only survey on 2026-12-14; line numbers are against the working tree at that time.

Suggested new names used below. The other surveys may settle these differently, and the link script has to follow whatever they decide:
`review-v2-method` -> `review-method`, `review-v2-engine` -> `review-engine`, `review-v2-lenses` -> `review-lenses`, `plan-v2-engine` -> `plan-engine`, `implement-v2-engine` -> `implement-engine`, `apply-v2-engine` -> `apply-engine`, `v2-dialogue` -> `dialogue`. Store and run paths: `review-v2.toml` -> `review.toml`, `.claude/review-v2/` -> `.claude/review/`, `.review-v2-runs/` -> `.review-runs/`, `.implement-v2-runs/` -> `.implement-runs/`.

## Summary table

| Path | Verdict | Reason |
|---|---|---|
| `claude/agents/flow-bootstrap.md` | CUT | Composes only the v1 envelope (v1 command names, v1 artifact names, the plansDirectory read). Ad hoc it is a Haiku spawn wrapping two `tomlctl` calls. Its one v2 caller is review-engine stage 0, which should call `tomlctl flow resolve`/`doctor` inline (cross-area). |
| `claude/agents/implement-deep.md` | REVISE | Written as the v1 apply/implement cluster worker: ledger ids, FILE-BUDGET/DISPATCH headers, task-store and execution-record rules, a v1-only description. Needs an ad hoc contract. |
| `claude/agents/implement-lite.md` | REVISE | Same as deep, plus the v1 vet step (`[vet-recommended]`, "promoting to the ledger") and the review/optimise-finding skip rule. |
| `claude/agents/research-deep.md` | REVISE | Description and caps cite v1 `/review` Agents 1-3, `/optimise` lenses and `/review-plan`. Shared blocks cite the ledger and the apply flow's budget. |
| `claude/agents/research-lite.md` | REVISE | Same as deep. The description cites `/review` Agents 4-6, `/plan-new` and `/plan-update`. |
| `claude/agents/verification.md` | REVISE | Still used by v2 (baselines, plan review, visual capture), but the description and :45 present it as v1-only. :192 points at the implementers' block. |
| `claude/agents/plan-challenger.md` | REVISE | `v2 plan` text, plus the `plan-v2-note-writer` block rename. |
| `claude/agents/plan-cold-reader.md` | REVISE | `v2 plan` text, plus the block rename. |
| `claude/agents/plan-executor.md` | REVISE (major) | About half the body is markdown-mode plan review: preamble sections, `## Tasks`, `plan_section`/`anchor_old`, the FORMAT CONTRACT fence, the `tasks list`/`show` path. That mode is dropped, so the flow-mode path becomes the only one. |
| `claude/agents/plan-investigator.md` | REVISE | `v2 plan` text, the block rename, and ledger wording inside the research blocks. |
| `claude/agents/plan-review-lead.md` | REVISE | Names the `plan-v2-review` Workflow, preloads `review-v2-engine` and reads references from `skills/review-v2-engine/...`. |
| `claude/agents/plan-worker-deep.md` | REVISE | `.implement-v2-runs/` paths, `"author":"implement-v2"`, `implement-v2 milestone Workflow`, `import-plan` in the forbidden-ops block, and the Windows/MSYS claim. |
| `claude/agents/plan-worker-lite.md` | REVISE | Same as deep. |
| `claude/agents/review-checker.md` | REVISE | `review-v2-method` preload and invocations, `v2 review` text, and the store-writer block rename and shrink. |
| `claude/agents/review-finder.md` | REVISE | `review-v2-method`, `v2 store`, `v2 flow's plan cell`, and the block rename. |
| `claude/agents/review-finder-cf.md` | REVISE | Same as finder (the `review-finder-body` parity block). |
| `claude/agents/review-surveyor.md` | REVISE (major) | Markdown-mode plan survey: `import-plan --dry-run` store-check, `format-contract`, `break-set-baseline`, the plan path. All of it dies with markdown mode. |
| `claude/agents/review-sweeper.md` | REVISE | Step 9 carries the markdown plan-row shape (`plan_section`, `anchor_old`, `anchor_new`), plus v2 naming. |
| `claude/agents/review-verifier.md` | REVISE | `review-v2-method` and v2 naming. "Flow-mode plan rows" becomes simply "Plan rows". |
| `claude/agents/ui-inspector.md` | REVISE | Description says `v2 milestone`. Otherwise clean. |
| `claude/workflows/implement-v2-milestone.js` | RENAME + REVISE | Becomes `implement-milestone.js`, meta `implement-milestone`. Its whenToUse names `implement-v2-engine`. |
| `claude/workflows/implement-v2-visual.js` | RENAME + REVISE | Becomes `implement-visual.js`, meta `implement-visual`. |
| `claude/workflows/plan-v2-investigate.js` | RENAME + REVISE | Becomes `plan-investigate.js`, meta `plan-investigate`. |
| `claude/workflows/plan-v2-prove.js` | RENAME + REVISE | Becomes `plan-prove.js`, meta `plan-prove`. |
| `claude/workflows/plan-v2-review.js` | RENAME + REVISE | Becomes `plan-review.js`, meta `plan-review`. It hard-codes `review-v2.toml` in the ledger-line check and calls `workflow('review-v2-pipeline')`. |
| `claude/workflows/review-v2.js` | RENAME + REVISE | Becomes `review-pipeline.js`, meta `review-pipeline`, so the file name and meta name finally match. Hard-codes `review-v2.toml`. |
| `claude/workflows/tests/harness.test.mjs` | REVISE | 90 `v2` hits: file loads, registry keys, test titles, the `LEDGER` constant. |
| `claude/workflows/tests/visual.test.mjs` | REVISE | 18 `v2` hits: file load, the meta-name assertion, test titles. |
| `claude/plugins/lumina-story-blocks/` (29 skills, README, CONVENTIONS) | CUT | Already decided (old lumina). It is not installed: absent from `~/.claude/plugins/installed_plugins.json`. |
| `claude/plugins/question-guard/` | KEEP | A generic `AskUserQuestion` guard (2-4 options, no "type it" options). It has no v1 or v2 dependency, its rules agree with the dialogue skill, and it is installed and enabled at user scope. |
| `claude/plugins/.claude-plugin/marketplace.json` | REVISE | Drop the `lumina` entry. The metadata description still says "lumina story/sprint blocks". |
| `claude/themes/kanso-zen.json` | KEEP (see open question) | Linked into `~/.claude/themes`. A second home for Claude themes beside `themes/claude/`. |
| `scripts/verify-plan-story-blocks.sh` | CUT | Gates only the lumina-story-blocks plugin. |
| `scripts/verify-shared-blocks.sh` | KEEP | Generic parity gate. It is also run by the tomlctl dispatch tests. |
| `scripts/shared-blocks.toml` | REVISE | Two block renames, several blocks shrink, and the v1 migration-history header goes. |
| `scripts/gate-stamp.sh` | REVISE | Drop the `plan-corpus` step (the v1 `import-plan` corpus test). The `LEGACY_STAMP` shim is optional cruft. |
| `scripts/doc-diff-gate.sh` | REVISE | G4 ledger-id prefixes `[OWTP]` are v1 ledger ids; the v2 ids are `F`/`U`/`D`/`C`/`H`. Comments cite lumina `R<n>`, the execution record and `docs/plans`. |
| `scripts/link-v2-review.sh` | RENAME + REVISE | Becomes `scripts/link-claude.sh`. Derive entries from the repo instead of a hard-coded v2 list, and prune stale links. |
| `scripts/link-v2-review.ps1` | RENAME + REVISE (or CUT, see open question) | Becomes `scripts/link-claude.ps1`, same changes. |
| `.githooks/pre-commit` | REVISE | Drop the plan-story verifier (:12) and the plan-corpus gate (:76-79). |
| `.git-blame-ignore-revs` | KEEP | One rustfmt sha; nothing v1. |
| `.claude/settings.json` | REVISE | Drop `plansDirectory` (v1 only) and the `lumina@dev-tools-local` entry. The lumina SessionEnd hook is an open question. |
| `.claude/gates.toml` | REVISE | Drop the `plan-corpus` gate (:54-57) and narrow the verifier regex (:60). |
| `.claude/commit-conventions.toml` | REVISE (cross-area) | Scopes `lumina-story-blocks` and `flow` ("flow-contract skills"). There are no `glimpse`, `workflows`, `xtask` or `statusline` scopes. |
| `.mcp.json` | KEEP or CUT (open question) | Only the `lumina` HTTP MCP server, which was unreachable this session. |
| `.gitignore` | REVISE | `*.premerge.md` (v1 merge rollback), `/.implement-v2-runs/`, and the `O45` ledger id in a comment. |
| `.gitattributes` | REVISE (minor) | A stale "Two of them carry the shared blocks" comment. Nothing v1-specific. |
| `config/nvim/` | KEEP | Unrelated editor config. |
| `xtask/` | KEEP | Installs `tomlctl` and `glimpse` only. Possible home for a `link` task (open question). |
| `statusline/` | KEEP | Coupled to agent names only in test fixtures (`implement-deep`, `research-deep`, `verification`), all kept. It reads no flow store. |
| `herdr-tools/herdr trace.txt` | CUT | A 24 KB Windows herdr input-trace debug log from 2026-08-24. Not tooling, and nothing reads it. It appears only in a replay fixture's file list. |
| `themes/` | KEEP (README fix) | Unrelated to the harness. `themes/README.md` documents `scripts/themes.sh`, which exists in no commit. |
| `Cargo.toml`, `.cargo/config.toml` | KEEP | Workspace and alias only. |

Counts: CUT 6 (`flow-bootstrap`, `lumina-story-blocks`, `verify-plan-story-blocks.sh`, `herdr-tools/`, plus the `plan-corpus` step and the `*.premerge.md` ignore, which are cuts inside REVISE files). RENAME 8 (6 Workflows, 2 link scripts). REVISE 27 (19 agents, 2 Workflow tests, marketplace, shared-blocks, gate-stamp, doc-diff-gate, pre-commit, settings, plus `gates.toml`, `.gitignore`, `.gitattributes` and commit-conventions). KEEP 11.

---

## Agents: REVISE details

### The theme for the five kept generic agents (implement-*, research-*, verification)

Nothing in v2 dispatches `implement-deep`, `implement-lite`, `research-deep` or `research-lite`. A repo-wide search shows their only remaining carrier caller is `/test-bootstrap` -> `research-lite`. They become purely ad hoc agents, and the main session picks them by their `description:` frontmatter. Every description is currently a list of v1 call sites, so the description rewrite is the single most important change. `verification` is still dispatched by v2: review baselines, `plan-v2-review.js:308` and `implement-v2-engine/references/visual.md:47`.

What each needs in order to stand alone: an input contract that a person or an ad hoc orchestrator can satisfy without a v1 carrier. That means a task or finding text and a file set. It does not mean a ledger id, a cluster id, `DISPATCH:`/`FILE-BUDGET:` headers or `tasks show --with body,files,deps`. The report shape stays parseable, but it no longer claims "the orchestrator's ledger writer parses these verbatim".

### `claude/agents/implement-deep.md`

- :3 description. Replace "DEFAULT for apply/implement work in flow commands … lite-eligibility gate … L-effort plan tasks … Used by /optimise-apply Step 4, /review-apply Step 4, /implement Phase 2 batches" with an ad hoc trigger: "Implement a change that needs judgement: cross-file reasoning, an outcome-level spec, or security-sensitive code, within a named file set. Reports per item applied/skipped/escalate."
- :10 opening. Drop "ledger items and plan tasks in flow commands" and "lite-eligibility gate". Say the caller hands it items (a change request, a review finding, a task) and a `files[]` set.
- :14 "The orchestrator's ledger writer parses these verbatim. `<id>` is the item's full ledger id (e.g. `O5`, `R12`)". Replace with "the caller parses these; `<id>` is whatever id the caller gave (a finding `F<n>`, a task ref, or a number you assign)".
- :20 the escalate canonical reasons. Keep them, but drop "The orchestrator answers a `cross-cut` or `stash-required` in-run" (that was the v1 apply-pipeline Step 4).
- :26 `file_notes` / `new_files` / `deleted_files`. `file_notes` still exists in v2 rows, but v2 workers are `plan-worker-*`, not this agent. Cut the sentence, or keep a generic "a file the spec marks new is created; one marked deleted is removed".
- :30 `FILE-BUDGET: <N | unlimited> for <ids>` header after `DISPATCH:` is the v1 `flow-contract-apply-constraints` budget. Cut it.
- :38 "`details` … an `Action` naming a deprecated API" are v1 ledger and plan field names. Make it generic: "the spec describes code that does not exist".
- :48-54 `implementer-verification` block: "even when `Acceptance` names one". `Acceptance` is the v1 plan-task field. Use "even when the request names one", and "the item's own narrow test when the request names one".
- :71 `file-edits` block: "The tree is Windows with MSYS". The repo now runs on Linux (WSL; this session's platform is `linux`). Make it platform-neutral: "files may be CRLF; scripted rewrites can flip line endings". This is shared with the plan-workers.
- :77-89 `forbidden-working-tree-ops` block. Keep the stash/reset rule and the `stash-required` escape. Drop "orchestrator's recovery protocol … if a rollback fires" (v1 Step 5.5 rollback). Rewrite :89 from "Never run `tomlctl tasks import-plan`, `add`, … the store and the execution record disagree" to "Never write a flow store (`tasks.toml`, `plan.toml`, a review store, `backlog.toml`) through any `tomlctl` write verb; read verbs are fine." Note that `import-plan` and the execution record disappear.
- :92-108 `backlog-candidates` block. Keep the `TANGENTIAL:` line, which `backlog-capture` mints from. Drop the `cheap-in-file` fifth field (:100, :105). It fed the v1 apply orchestrator's "fix it in-run" decision, which v2 has no equivalent of. Cross-area: `claude/skills/backlog-capture/SKILL.md:111` and `:158` describe it and cite these agent files.
- :110-123 `tomlctl-for-agents` block. `tomlctl items get <file> <ids>` targets v1 ledgers. Keep `items list` (v2 engines use it on `tasks.toml`/`plan.toml`), and swap the ledger example for `tomlctl review show <ids> --for implementer --slug <slug>` so an ad hoc agent applying a v2 finding knows the projection.
- :125-132 `implementer-report-lines`. "The orchestrator records it" (into the v1 execution record as a `deviation` entry). Use "the caller collects it".
- :136-139 output shape `## Cluster <cluster-id>`. Use `## <ids> — applied N items`, as lite already does.
- Keep :22 "Delivering it" (teammate safety), :40-46 external docs, :56-60 browser (DEV SERVER line, now optional) and :62-64 commit discipline.

### `claude/agents/implement-lite.md`

All of deep's changes apply. Equivalent lines: :3, :10, :28, :73 (Acceptance), :80 (Acceptance), :93 (Windows), :99-111 (forbidden block), :122/:127 (cheap-in-file), :152 (deviation). Lite-only:
- :3 description is "ledger items (review/optimise findings) … lite-eligibility gate … /optimise-apply Step 4, /review-apply Step 4, /implement Phase 2". Rewrite it ad hoc: "Apply a fully specified mechanical change inside a named file set; escalates rather than guesses."
- :12 "The orchestrator vets your output before promoting `applied` transitions to the ledger" is the v1 `flow-contract-apply-vet-implement-lite` step. Say instead "the caller may inspect what you wrote".
- :18 workflow step 1 fetches through `tomlctl tasks show <id> --slug <slug> --with body,files,deps`, the v1 task-body fetch. Use "the request carries the spec, or names the command that fetches it".
- :28 "`O5` for an optimise finding, `R12` for a review finding … the task id for /implement" (v1 ids and command).
- :33, :56, :164 `[vet-recommended]` keeps its value as an "I'm unsure, look here" flag. Reword it as "flag for the caller to inspect" with no vet-step promise.
- :36 `skipped <id>: requires user confirmation on public API / schema change — a review or optimise finding … A plan task's Action is plan-approved`. Make it source-neutral: "when the change alters a public API, schema or dependency and the request did not say that is intended".

### `claude/agents/research-deep.md`

- :3 description. "for flow commands … (/optimise all five lenses), (/review Agents 1, 3), (/review Agent 2), (/review-plan all four lenses)" all name v1. Rewrite it ad hoc: "Judgement-licensed investigation of a codebase, library or plan question (performance, architecture, security, design critique); read-only; returns graded findings."
- :12-18 `research-method` block. "items already in the ledger" should become "items already recorded (a review store or the backlog)". Cross-area: the same phrase is probably in `research-methods` SKILL.md.
- :53-72 `research-finding-record` block. "such as the ledger's `severity`, `effort` and `category`" should become "such as a severity". Also "Declare every file the fix touches … the declared set is the apply flow's budget" (:69). The v1 apply budget is gone, so make it "the declared set is the fix's file list". `needs-plan` routing "so the orchestrator routes it to planning" stays valid ad hoc as "say it needs a plan".
- :82 caps. "`/review` and `/review-plan` raise the ceiling to 20 … `/review` caps the security lens at 5" name v1 callers. Use "the dispatch prompt's values win". Nothing in v2 dispatches research-*, since v2 review uses `review-finder`.
- Keep the Licence section, the read-only block and the delivering block.

### `claude/agents/research-lite.md`

- :3 description. "/review Agent 4 … 5 … 6 … /test-bootstrap … /plan-new tech research, /plan-update catchup" name v1. Rewrite it ad hoc as "mechanical lookups: library versions, API signatures, docs, tooling".
- :15, :66, :79: the same shared-block edits as deep.
- :92 caps: "`/review` raises the ceiling to 20". Drop it.
- :28-36 escalate-to-deep tag: "The orchestrator re-dispatches the lens". In ad hoc use the main session reads the tag, so this is fine. Optionally say "the caller".

### `claude/agents/verification.md`

- :3 description: "Used by /implement checkpoint gates and Phase 3, /optimise-apply Step 5, /review-apply Step 5" (all v1). Replace it with the real users: review baselines (surveyor-resolved checks), the plan review's baseline step, implement's visual capture, and ad hoc "run these commands under budgets".
- :45 "A v2 gate is run by `tomlctl gate run-list` and no longer dispatches this agent; the v1 carriers do." Use "A milestone gate runs through `tomlctl gate run-list`, not this agent."
- :192 "(The same rule binds the implement agents — see the `forbidden-working-tree-ops` block in `claude/agents/implement-{deep,lite}.md`.)" This survives, since the implementers are kept, but it is cosmetic. Delete it or keep it.
- Body otherwise generic. The Windows `cygpath`/`winpid` branches are cross-platform guards; keep them.

### `claude/agents/flow-bootstrap.md`: CUT (verdict on ad hoc value)

Every input and output field is v1. `command` takes v1 command names: `review-v2-engine/SKILL.md:79` admits "The envelope builder knows only the v1 names". `require_artifacts` takes `review_ledger`/`optimise_findings`/`execution_record`/`plan_review_findings`/`tasks`. Step 5 is the `plansDirectory` read for `plan-new`/`plan-update`/`review-plan`, and :50 tolerates "a legacy `cwd`". Steps 3 and 4 are exactly `tomlctl flow resolve --with-staleness --json` and `tomlctl flow doctor --slug <s> --json`, so as an ad hoc agent it is a Haiku spawn wrapping two commands. No ad hoc value.

Prerequisites before deleting it (cross-area):
- `review-v2-engine/SKILL.md:79` stage 0 (with `/review-v2`, `/optimise-v2` and `/review-plan-v2` stage 0 via `flow-contract-flow-context`) must resolve the flow by calling `tomlctl flow resolve`/`doctor` directly.
- `review-v2-engine/SKILL.md:170` counts `flow-bootstrap` in the run's agent total. Drop that.
- `tomlctl flow envelope build` (`tomlctl/src/flow/envelope.rs`, `cli/types/flow.rs:71,158,326-334`) and the `tomlctl` skill's rows at `SKILL.md:49-50,70` and `references/flow.md:367` exist only for this agent.

---

### `claude/agents/plan-executor.md`: REVISE (major)

The plan family becomes flow-only once markdown mode is dropped.
- :3 description: "Dry-runs plan tasks for a v2 plan review … the plan's preamble sections and one task at a time from the flow's task store … the v2 review store". Drop `v2`. "Preamble sections" should become "the brief and design".
- :9 / :16 `review-v2-method` should become `review-method`. :12 "v2 plan review" loses `v2`.
- :20 "Read `pack.md` for its `STORE CHECK` and `FORMAT CONTRACT` fences". FORMAT CONTRACT is markdown-only, so drop it. "The cell's `plan_documents` … may name a plan other than the flow's own" is the markdown multi-document path; drop it. `--scope` is never used for a plan run once the family is flow-only, so the store flag is `--slug` only.
- :24 delete the markdown half: preamble list "Summary, Context, Scope, User Decisions, Approach, Success Criteria, Verification Commands, Execution Policy, Risks and After Merge", "Do not read the plan's `## Tasks`…", and the `tasks list --select id,ref` then `tasks show --with body,files,deps` fetch. What remains is the flow path: `tomlctl plan view --slug <slug> --for worker --task <n>`, and the preamble from `brief.md` and `design/*.md`.
- :28-34 the dry-run checklist. "Action and Detail", "Files line" and "effort tag" are the v1 field vocabulary. Re-anchor to the v2 worker view: action, detail, files, outcome, accept checks, premises and means.
- :36 delete "Plan-family rows anchor to the plan: `file` is the plan path, `line` the heading line of `plan_section`, `symbol` the task ref, and `anchor_old`…". Keep only the `target`/`expect`/`new` shape (`plan-records.md`).
- :46-50 `review-v2-store-writer` block: rename it and drop the `tomlctl tasks import-plan` clause.

### `claude/agents/review-surveyor.md`: REVISE (major)

- :3 / :10 / :13 / :25 drop `v2` from the text and from the `review-v2-method` name.
- :19 read-verb list: drop `tomlctl tasks import-plan --dry-run`. `tasks check` stays only if `tomlctl tasks check` survives the tomlctl survey.
- :26 step 2: "the plan path for the plan family (or, on a v2 flow, a `flow: <slug>` line in its place, which puts the run in flow mode)". The plan family always carries `flow: <slug>`, and "flow mode" stops being a mode.
- :31 step 7: delete the `store-check` markdown branch ("uses only `tomlctl tasks import-plan --dry-run` and `tomlctl tasks check --plan`") and "since the import refuses a v2 flow, and `format-contract` is not run". `store-check` becomes `plan check` + `tasks check --slug`. Cross-area: the catalogue checks `format-contract.md` (markdown-only, CUT) and `store-check.md` (REVISE) in `claude/skills/review-v2-lenses/checks/`.
- :32 step 8: "`break-set-baseline` … in flow mode it is not run and resolves `none — v2 flow carries no predicted break sets`". Cross-area: `checks/break-set-baseline.md` has `families = ["plan"]` and discovers from markdown `## Verification Commands` and task Acceptance, so it dies with markdown mode. Drop the sentence here.
- :36 step 12: "for the plan family the task list from `tomlctl tasks list --slug <slug>` with each task's effort. In flow mode the scope is…" should become flow-mode text only.
- :37 step 13 fences: drop `FORMAT CONTRACT` and `BREAK-SET BASELINE`.
- :52-56 store-writer block: rename and shrink.

### `claude/agents/review-sweeper.md`

- :3, :10, :13, :24, :40 `v2` and `review-v2-method`.
- :30 step 6 "On a plan review the plan's tasks are the diff" is fine. "When that diff is empty because the flow's files are untracked…" stays.
- :37 step 9: delete the markdown plan-row sentences ("`file` is the plan path, `line` the heading line of `plan_section`, … `anchor_old` … `anchor_new` … Plan rows carry no `old`"). Keep the `target`/`expect`/`new` form as the only plan-row shape. "On a v2 flow (the assignment names the flow)" should become "On a plan review".
- :51-55 store-writer block.

### `claude/agents/review-verifier.md`

- :3, :9, :13, :17, :19, :50 `v2` and `review-v2-method`.
- :46 "**Flow-mode plan rows.** On a v2 flow every plan cleanup comes to you" should become "**Plan rows.** Every plan cleanup comes to you". Flow mode is the only mode.
- :65-69 store-writer block.
- The "Reproduce check" section (:~70-75) refers to "An apply flow": keep it, since it is the v2 `/apply` path.

### `claude/agents/review-checker.md`

- :3, :10, :13, :19, :38, :58 `v2` and `review-v2-method`. The "plan-family rows route to the verifier and never reach it" in :3 stays.
- :68-72 store-writer block.

### `claude/agents/review-finder.md` and `review-finder-cf.md` (parity block `review-finder-body`)

- :3 descriptions: "composed v2 review", "v2 review store". The cf description also says "preloads only review-v2-method".
- :9 (cf :10) the `skills:` preload `review-v2-method`. This must change in the same commit as the skill dir rename. A preload of a missing skill is silent, so it fails without an error.
- :14, :18-20, :29, :43, :50 `v2` and `review-v2-method` text.
- :41 check cell: "Judge the break-set preconditions against the recorded `break-set-baseline` log". Drop it once that check is cut (cross-area).
- :49 "on a v2 flow's plan cell also the flow's `tasks.toml` or `plan.toml`" should become "on a plan cell…".
- :57-61 store-writer block.

### `claude/agents/plan-review-lead.md`

- :3 / :13 "inside the `plan-v2-review` Workflow on a v2 plan review run" should become `plan-review` with no `v2`.
- :9 `skills: - review-v2-engine` should become `review-engine`. The same atomic-rename hazard applies as for the finders.
- :17-18 "never load the `review-v2-lenses` skill", plus reference paths `skills/review-v2-engine/references/compose.md` and `…/triage-and-close.md` read from the config dir. All three paths change.
- :26 `ledger:` is the agent-correlation key. See the cross-area note on whether to keep that key name.

### `claude/agents/plan-worker-lite.md` / `plan-worker-deep.md`

The lines are identical in both files unless noted.
- :3 description "approved v2 plan … the implement-v2 milestone Workflow". Drop `v2` and use "the implement-milestone Workflow".
- :10 "approved v2 plan".
- :36, :169 `test -f .implement-v2-runs/<slug>/drain.json` should become `.implement-runs/`.
- :57 inputs question JSON `"author":"implement-v2"` should become `"author":"implement"`. Cross-area: check whether `tomlctl inputs` or glimpse validate or filter on `author`, and migrate existing `inputs.toml` rows. `"ledger":"plan"` is an inputs-store field name and stays unless the inputs schema changes.
- :66-67, :197-198 (deep :193-194) staged writes under `.implement-v2-runs/<slug>/`.
- :196 (deep :192) `plan-worker-forbidden-ops` block: drop `import-plan` from "no `tasks add`, `add-many`, `remove`, `render` or `import-plan`".
- :209 (deep :205) `file-edits` block: the Windows/MSYS claim (shared with the implementers).
- Keep :6 "without that line it is `plan-worker-lite` or `plan-worker-deep`": agent names unchanged.

### `claude/agents/plan-investigator.md`, `plan-challenger.md`, `plan-cold-reader.md`

- Descriptions and openers: plan-investigator :3/:12 "v2 plan"; plan-challenger :11; plan-cold-reader :3/:10.
- Rename the block `plan-v2-note-writer` to `plan-note-writer`: markers at plan-investigator :92/:116, plan-challenger :55/:79, plan-cold-reader :57/:81, and in `shared-blocks.toml:149`.
- plan-investigator :35/:68/:81: the research-block ledger wording, the same edits as research-*.

### `claude/agents/ui-inspector.md`

- :3 "a v2 milestone's" should become "a milestone's". Everything else is generic. The rubric path under `${CLAUDE_CONFIG_DIR:-$HOME/.claude}/skills/ui-capture/` is unchanged.

---

## Workflows

| File | New file | Meta name now | New meta name | Internal edits |
|---|---|---|---|---|
| `implement-v2-milestone.js` | `implement-milestone.js` | `implement-v2-milestone` | `implement-milestone` | :3 "one v2 milestone", :4 "implement-v2-engine skill". Agent types `plan-worker-*` unchanged. Note paths `docs/flows/<slug>/notes/run/` unchanged. |
| `implement-v2-visual.js` | `implement-visual.js` | `implement-v2-visual` | `implement-visual` | :3, :4 `implement-v2-engine`. :22 comment cites `tests/visual.test.mjs` (fine). |
| `plan-v2-investigate.js` | `plan-investigate.js` | `plan-v2-investigate` | `plan-investigate` | :3, :4 `plan-v2-engine`. |
| `plan-v2-prove.js` | `plan-prove.js` | `plan-v2-prove` | `plan-prove` | :3, :4 `plan-v2-engine`. |
| `plan-v2-review.js` | `plan-review.js` | `plan-v2-review` | `plan-review` | :3/:8 `review-v2-pipeline`, :4 "by /review-plan-v2 in flow mode", which becomes "by /review-plan". :76-77 the exact-match check `ledger: .claude/flows/${slug}/review-v2.toml` must track the store rename. :358/:371/:384 `workflow('review-v2-pipeline', …)` and messages. |
| `review-v2.js` | `review-pipeline.js` | `review-v2-pipeline` | `review-pipeline` | :3 "one review-v2 wave", :4/:18 `review-v2-engine`. :105 and :140 `ledger: .claude/flows/${slug}/review-v2.toml`. |

- Bump each `SCRIPT_VERSION` when a prompt string changes: review 5, plan-review 4, milestone 9, visual 2, investigate 2, prove 2.
- Workflow meta names share the skill namespace (they appear in the session's skill list). `plan-review` does not collide with the `/review-plan` command, but the two are easy to confuse. An alternative is `review-plan-flow`; see the open questions.
- `tests/harness.test.mjs`: :1-2 header, :42-46 registry (`'review-v2-pipeline': load('review-v2.js')`, etc.), about 85 test titles prefixed `review-v2`/`plan-v2-review`, and :257 `const LEDGER = 'ledger: .claude/flows/demo/review-v2.toml'`. `tests/visual.test.mjs`: :1, :29 `load('implement-v2-visual.js')`, :39, :87 `assert.match(SOURCE, /name: 'implement-v2-visual'/)`, and the test titles.
- Cross-area (tomlctl): `tomlctl/src/cli/dispatch/tests/lint.rs:171` runs `node --test claude/workflows/tests/`, and `:1376` checks every `Workflow \`<name>\`` mention resolves to a script's meta name. Every skill or command text naming the old Workflow names has to change in the same commit, or `dispatch-tests` fails.

---

## Plugins and themes

- `claude/plugins/lumina-story-blocks/`: CUT the whole directory. Also clean up:
  - `marketplace.json:5-16`: remove the `lumina` plugin entry and rewrite the metadata description "(lumina story/sprint blocks)".
  - `.claude/settings.json`: remove `"enabledPlugins": {"lumina@dev-tools-local": false}`.
  - `scripts/verify-plan-story-blocks.sh` and its hook and `gates.toml` wiring (below).
  - `.claude/commit-conventions.toml`: the `lumina-story-blocks` scope.
  - CLAUDE.md "Developer setup" and memory notes, which are the other surveys' areas.
  - The config dir carries no install of it; only `question-guard` is under `~/.claude/plugins/cache/dev-tools-local/`.
- `claude/plugins/question-guard/`: KEEP. Standalone TypeScript `tool.check` hook on `AskUserQuestion`, with its own `register.test.ts`. No reference to any v1 or v2 skill, command or store. Installed at user scope (`installed_plugins.json`) and enabled in `~/.claude/settings.json`. `tomlctl/src/plan/run_report.rs:921,933` uses `claude plugin test claude/plugins/question-guard` only as test data.
- `claude/themes/kanso-zen.json`: KEEP. It is the only file in `claude/themes/`. Eggshell's Claude themes live in `themes/claude/`. Both are linked into `~/.claude/themes/`.

---

## Scripts, hook and gates

### `scripts/shared-blocks.toml`: block-by-block

| Block | Carriers after the cut | Fate |
|---|---|---|
| `forbidden-working-tree-ops` | implement-deep, implement-lite | Survives, shrinks: drop the task-store and execution-record paragraph and the rollback wording. Cross-area: `tomlctl/src/cli/dispatch/tests/skills.rs:409-544` pins this block's shell hash, so editing it means repinning there. `tomlctl` skill `references/flow.md:427,440` uses it as the `blocks verify` example. |
| `file-edits` | implement-deep, implement-lite, plan-worker-deep, plan-worker-lite | Survives. Revise the Windows/MSYS claim. |
| `backlog-candidates` | implement-deep, implement-lite | Survives, shrinks: drop `cheap-in-file`. |
| `implementer-verification` | implement-deep, implement-lite | Survives. `Acceptance` becomes "the request". |
| `implementer-report-lines` | implement-deep, implement-lite | Survives. "orchestrator records it" becomes "the caller collects it". |
| `tomlctl-for-agents` | implement-*, research-*, plan-investigator, plan-worker-* (7) | Survives. Swap the ledger `items get` example for `review show --for implementer`. |
| `plan-worker-procedure` | plan-worker-* | Survives. `.implement-v2-runs` becomes `.implement-runs`. |
| `plan-worker-forbidden-ops` | plan-worker-* | Survives. Drop `import-plan`. |
| `research-method` | research-*, plan-investigator | Survives. Ledger wording. |
| `research-read-only` | research-*, plan-investigator | Survives unchanged. |
| `plan-read-only` | plan-challenger, plan-cold-reader | Survives unchanged. |
| `research-finding-record` | research-*, plan-investigator | Survives. Ledger and apply-budget wording. |
| `research-delivering` | 13 agents (flow-bootstrap is not one) | Survives unchanged. |
| `plan-v2-note-writer` | the 3 plan note agents | RENAME to `plan-note-writer` (manifest :149 and 6 marker lines). |
| `review-v2-store-writer` | 7 review agents | RENAME to `review-store-writer` (manifest :158 and 14 marker lines). Shrinks: drop `tomlctl tasks import-plan` without `--dry-run`. |
| `review-finder-body` | review-finder, review-finder-cf | Survives. Content edits as above. |
| `gnu-awk-resolver` | doc-diff-gate.sh, verify-shared-blocks.sh | Survives unchanged. |
| `shipped-gitignore` | `tomlctl/src/test_support.rs`, `tomlctl/tests/common/mod.rs` | Survives unless the tomlctl survey changes those files. |

No block dies outright: every block lists only kept agents and scripts. Delete the header's :4-21 "Migration policy (progressive-disclosure overhaul…) Wave 2 …" history. It narrates v1 carrier migrations, which belong in git history, and the documentation rule forbids change history in files. Also rewrite the `:76-79` comment "in place of the implementers' working-tree … blocks … a v2 worker writes those into its run note" without `v2`.

### `scripts/verify-plan-story-blocks.sh`: CUT

Remove `.githooks/pre-commit:12`. In `.claude/gates.toml:60`, change `match = '^bash scripts/verify-(shared|plan-story)-blocks\.sh$'` to `'^bash scripts/verify-shared-blocks\.sh$'`.

### `scripts/gate-stamp.sh`: REVISE

- :23 remove `plan-corpus` from `STEPS`, and delete :32-33 `COMMAND/ROOTS[plan-corpus]`. The `tasks_corpus` test dry-runs `tasks import-plan` over `docs/plans/`, which is pure v1.
- Cross-area: `tomlctl/tests/tasks_corpus.rs`, its `[[test]]` in `tomlctl/Cargo.toml:27-28`, and `tomlctl/tests/it.rs:3,138`, which excludes it.
- :27-31 the `dispatch-tests` roots comment and roots stay.
- Optional: :19 `LEGACY_STAMP` and :121 `rm -f "$LEGACY_STAMP"` are a 2026-11-13 migration shim from the single-file stamp. Under the no-compat rule it can go once every clone has run `gate-stamp.sh run`.

### `.githooks/pre-commit`: REVISE

- :12 remove the `verify-plan-story-blocks.sh` call.
- :76-79 remove the `docs/plans/**/*.md` to `gate plan-corpus` block.
- :70-74 the dispatch-tests trigger stays. `claude/workflows/.*\.m?js` already covers the renamed scripts and tests.

### `.claude/gates.toml`: REVISE

- :54-57 remove the `plan-corpus` `[[gate]]`.
- :60 narrow the verifier regex (above).

### `scripts/doc-diff-gate.sh`: REVISE

- :171-175 `LEDGER_DENY='[OWTP]'` with "`R<n>` is a durable lumina requirement id … `E<n>` is an execution-record entry". These are v1 ledger prefixes (optimise `O`, task `T`, plan-review `P`, …). The v2 ids that leak into source are finding `F<n>`, review run `U<n>`, decision `D<n>`, contract `C<n>` and handover `H<n>` (see `review-v2-method/references/plan-records.md`). Retarget the class to the v2 prefixes, starting with `F` and `U`, which are the most likely leaks. `D`/`C`/`H` collide with ordinary identifiers, so measure the false-positive rate with `--range` before widening. Drop the lumina and execution-record notes.
- :167-169 `EXCLUDE_RE` exempts `docs/plans/` and `.claude/flows/`. Add `docs/flows/`, the v2 authored-file home. Keep `docs/plans/` only if the docs survey keeps that directory.
- :218 `PHASE_RE` "phase N.N / user decision N" is v1 plan vocabulary. Consider adding the v2 analogues, such as "milestone M<n>" or "decision D<n>", or leave it as is. The comment-rule text in `.claude/rules/documentation.md` already says "plan phase".

### `scripts/link-v2-review.sh` / `.ps1`: RENAME to `scripts/link-claude.{sh,ps1}` + REVISE

What the renamed scripts must do:
1. **Derive the entry set from the repo, not a hard-coded list.** Link every `claude/agents/*.md`, `claude/commands/*.md`, `claude/workflows/*.js` (not `tests/`) and every `claude/skills/*/` directory, plus `claude/themes/*.json` and `themes/claude/*.json` into `themes/`. Today's hard-coded list held only v2 entries. That is why every non-v2 entry in `~/.claude` (implement-*, research-*, verification, `commit`, `backlog`, `backlog-clear`, `test-bootstrap`, all `flow-contract-*`, `backlog-capture`, `commit-conventions`, `documentation-conventions`, `research-methods`, `test-author`, `tomlctl`, themes) was linked by hand on 2026-12-11 during the WSL move, with `*.bak-20261211` copies of the old Windows set left beside them. No script in the repo reproduces the current config dir.
2. **Prune stale links.** Remove every symlink in `$config/{agents,commands,skills,workflows,themes}` whose target resolves inside `$repo/` and either dangles or is not in the current entry set. Never touch a link pointing outside the repo (for example `themes/eggshell-system.json -> /mnt/c/Users/rossa/.claude/themes/eggshell-system.json`), a real file, or a real directory. Today's script "never deletes", so after the cut it would leave every v1 link dangling.
3. **Report a renamed target.** When a link exists at the new name but points at a different repo path, refuse as today, so that a rename is visible.
4. Keep `--dry-run`, which should list `would remove` lines too, and the exit codes.
5. Remind the user that changed agent and SKILL.md bodies reach only new sessions. CLAUDE.md records that edits to a linked `SKILL.md` do not reach a running session.

---

## Hooks and settings

- `.claude/settings.json` (project):
  - Remove `"plansDirectory": "docs/plans/"`. It is read only by flow-bootstrap step 5, the `flow-contract-plansdirectory-prompt` skill and `/review-plan-v2` markdown mode, all of which are cut.
  - Remove `"enabledPlugins": {"lumina@dev-tools-local": false}`.
  - Keep `tomlctl.flowStoresTracked` (v2 `flow_tracking`) and the `tomlctl` allow and deny permissions.
  - The `SessionEnd` HTTP hook to `http://127.0.0.1:24817/api/sessions/ingest` is the lumina server. Open question.
- `~/.claude/settings.json` (user scope, outside the repo, for the user to tidy):
  - `permissions.allow` holds `Bash(grep -cE '\\.claude[\\/]optimise-findings')`, a v1 remnant.
  - Hooks wire `glimpse hook` (SubagentStart/Stop, TeammateIdle), `herdr-agent-state.sh` and `block-empty-python-stdin.py`. None of these are v1.
  - `skillOverrides` turns off `tdd` and `test-author`. `tdd` there is a third-party skill name. Note that the repo's own `test-author` skill is overridden off although it is linked.
- `.mcp.json`: only the `lumina` MCP server (ECONNREFUSED this session). See the open questions.

## Ignore files

- `.gitignore`:
  - Cut `*.premerge.md`, the `/plan-update` and `/review-plan` merge rollback siblings, together with its comment.
  - Rename `/.implement-v2-runs/` to `/.implement-runs/` and fix its comment.
  - The `*.toml.lock` comment reads "(O45 — ephemeral coordination files…)", a v1 ledger id in a comment. Drop "O45 —".
  - Keep `/BACKLOG-RUN.md`, `/.ui-capture/`, `.claude/settings.local.json`, and the lumina `bun.lock` and `*.db` lines while the lumina crate stays.
  - `.review-v2-runs/` is deliberately not ignored; memory says it was un-ignored on purpose on 2026-11-12. CLAUDE.md's "Run artifacts under `.review-v2-runs/` … are git-ignored" is therefore stale (cross-area, docs).
- `.ignore`: none at the repo root.
- `.gitattributes`: no v1 path pins. The :20-23 comment "Two of them carry the shared blocks" is stale, since nearly every agent now carries a block. Optionally pin `claude/workflows/**` to LF alongside `claude/agents` and `claude/commands`, since the Workflow tests and `shared-blocks` read them.

---

## Config-dir link cleanup

Current state of `~/.claude`: every entry is a symlink into `/home/ross/dev/dev-tools/claude/...`, made 2026-12-11 10:37. Backups `agents.bak-20261211`, `commands.bak-20261211`, `skills.bak-20261211` and `kanso-zen.json.bak-20261211` are not loaded, but they hold old Windows copies of the v1 set. The skills backup includes `flow-contract-task-visibility`, which is already gone from the repo. Deleting them is for the user to decide.

Links that dangle and must be removed once their sources are cut or renamed:
- `agents/`: `flow-bootstrap.md`.
- `commands/`: `plan-new.md`, `plan-update.md`, `review-apply.md`, `optimise-apply.md`, `tdd.md`, plus the six `*-v2.md` links (`apply-v2`, `implement-v2`, `optimise-v2`, `plan-v2`, `review-plan-v2`, `review-v2`) once they are renamed. Also `test-bootstrap.md` if the commands survey cuts it.
- `skills/`: all 18 `flow-contract-*` links that the skills survey cuts: `apply-constraints`, `apply-dependency-sort`, `apply-pipeline`, `apply-rollback-protocol`, `apply-vet-implement-lite`, `execution-record-schema`, `flow-context`, `ledger-disposition-sweep`, `ledger-schema`, `plan-output-format`, `plan-restructure`, `plansdirectory-prompt`, `reconciler`, `showcase-bundle`, `task-store`, `user-inputs`, `vet-research`. Plus the eight v2-named skills after their rename (`apply-v2-engine`, `implement-v2-engine`, `plan-v2-engine`, `review-v2-engine`, `review-v2-lenses`, `review-v2-method`, `v2-dialogue`), and `test-author` if it goes with `/tdd`.
- `workflows/`: all six (`implement-v2-milestone.js`, `implement-v2-visual.js`, `plan-v2-investigate.js`, `plan-v2-prove.js`, `plan-v2-review.js`, `review-v2.js`).

Links that silently change content without being touched: `commands/implement.md`, `review.md`, `optimise.md` and `review-plan.md` already point at the paths the renamed v2 carriers will occupy. They will start serving the new carrier with no link change, which is correct, but a session started mid-rename sees whichever file is on disk.

New links needed: `commands/plan.md`, `commands/apply.md`, the renamed skills and the six renamed Workflows.

Ordering hazard: agent frontmatter `skills:` preloads (`review-v2-method` in 7 review agents, `review-v2-engine` in `plan-review-lead`) and Workflow `agentType`/`workflow()` names resolve by name at run time. Rename the skill dirs, frontmatter, Workflow meta names and callers in one commit, run the link script (prune + make), then start a new session.

Not repo-managed: `themes/eggshell-system.json` points to `/mnt/c/...` and must be left alone. `skills/synced/` is harness-managed.

---

## Cross-area notes

- **review-v2-engine stage 0 depends on v1.** `review-v2-engine/SKILL.md:79` and the `/review-v2`, `/optimise-v2` and `/review-plan-v2` carriers use the `flow-contract-flow-context` skill and the v1 envelope with v1 command names. Cutting `flow-bootstrap`, `flow-contract-flow-context` and `tomlctl flow envelope build` requires rewriting stage 0 to call `tomlctl flow resolve`/`doctor` directly. `:170` counts `flow-bootstrap` in the agent total.
- **Catalogue checks die with markdown mode.** `review-v2-lenses/checks/format-contract.md` and `break-set-baseline.md` (plan family, markdown `## Verification Commands`/Acceptance) should be CUT. `store-check.md` loses its `import-plan --dry-run` half. The surveyor, finder and executor edits above assume this.
- **The shared-block hash is pinned in Rust.** `tomlctl/src/cli/dispatch/tests/skills.rs:409-544` pins `forbidden-working-tree-ops`'s hash, so the block edit needs a repin there. `tomlctl/src/blocks.rs` and `skills.rs:107-305` read the manifest dynamically, so the block renames need no Rust change.
- **Workflow name lint.** `tomlctl/src/cli/dispatch/tests/lint.rs:1376` fails on any skill or command text naming a Workflow that no script's meta name matches. Rename all callers in the same commit.
- **The `ledger:` prompt key.** Workflows (`review-v2.js:102-106,140,245-247`, `plan-v2-review.js:76-77`) and `plan-review-lead.md:26` emit `ledger: .claude/flows/<slug>/review-v2.toml` for agent correlation (tomlctl `agents` and glimpse read it at column 0). The path must follow the store rename. Renaming the key itself (for example `store:`) is a v1-flavoured cleanup that touches tomlctl's correlator. Leave the key unless the tomlctl survey wants it.
- **`cheap-in-file` in backlog-capture.** `claude/skills/backlog-capture/SKILL.md:111,158` documents the field and cites the implementer agents. Drop it in both places.
- **The research-methods skill.** It probably carries the same "items already in the ledger" wording as the agents' `research-method` block.
- **`inputs.toml` author value.** `"author":"implement-v2"` in worker questions. Check tomlctl inputs and glimpse for consumers before renaming it, and migrate existing rows.
- **CLAUDE.md is stale in three places.** It says `.review-v2-runs/` is git-ignored (it is not). It says the hook runs `verify-plan-story-blocks.sh` and the plan corpus. It says `scripts/link-v2-review.*` link "every v2 command…" while non-v2 entries are hand-linked.
- **`.claude/commit-conventions.toml`.** Drop the `lumina-story-blocks` scope and the "flow-contract skills" mapping. Consider adding `glimpse`, `workflows`, `xtask` and `statusline` scopes, which recent history uses.
- **Repo-level `.claude/skills/`.** `testing-discipline` belongs to `/tdd`, which is being dropped. `adopt-flow-registry` should be checked against v2's `active-flow.toml` use. These are the skills survey's call.
- **Old Windows paths.** `implement-*` and `research-*` grant `mcp__playwright__browser_*`. That matches the per-project `.mcp.json` `playwright` server name from the user CLAUDE.md, so keep it. The Windows/MSYS gotchas across CLAUDE.md and the `file-edits` block predate the WSL move.
- **The `themes/README.md` deploy script never existed.** "Deploying" documents `scripts/themes.sh status|deploy|remove|check`, which is in no commit (`git log --all -- scripts/themes.sh` is empty). Either write it or fix the README.

## Open questions for the user

1. **Cut `flow-bootstrap` outright?** Recommended: yes. It has no ad hoc value, and its only v2 caller, review stage 0, should call `tomlctl flow resolve` directly. You said to keep every named agent, so this needs your say-so.
2. **Keep the PowerShell link script?** The repo now runs on Linux/WSL. Options: keep `link-claude.ps1` beside `link-claude.sh`, drop it, or replace both with a cross-platform `cargo xtask link` (one implementation, with prune logic in Rust and tests).
3. **The lumina server hooks.** Keep the project `SessionEnd` HTTP hook to the lumina server (`:24817/api/sessions/ingest`) and `.mcp.json`'s `lumina` server? They belong to the lumina app, not the cut story-blocks plugin, so they stay only if the lumina crate itself stays.
4. **Name of the plan-review Workflow.** `plan-review` reads close to the `/review-plan` command. Alternatives: `review-plan-flow` or `plan-review-run`.
5. **One home for Claude themes.** Move `claude/themes/kanso-zen.json` into `themes/claude/`, or cut it if Kanso Zen is retired (the active theme is `eggshell-system`)?
