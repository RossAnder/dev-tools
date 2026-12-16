Verdict: restructure — one pre-flight owner replaces the carriers' hand-kept pre-flights and their capability lists, and the rest extends named existing owners, each of which already holds a copy this work would otherwise have to edit twice.

```toml sources
read_at = "76465e0182cb1294b5fc4b540be6ea4a6997d39a"
dirty = []

[[source]]
path = "claude/commands/implement.md"
line = 27
claim = "implement's pre-flight holds a hand-kept list of about 100 capability names and a stop instruction stated twice"

[[source]]
path = "claude/commands/apply.md"
line = 32
claim = "apply repeats implement's whole list plus its own names, and says it must hold everything /implement requires"

[[source]]
path = "claude/commands/apply.md"
line = 37
claim = "apply's pre-flight ends at step 6 with no commit-hook check, though implement-engine commits for it"

[[source]]
path = "claude/commands/plan.md"
line = 36
claim = "plan carrier holds a third capability list"

[[source]]
path = "claude/skills/review-engine/SKILL.md"
line = 77
claim = "review-engine keeps its pre-flight and capability list in the engine (Stage 0), not the carrier: a second pattern for the same concern"

[[source]]
path = "claude/skills/review-engine/references/plan-flow.md"
line = 37
claim = "a fifth capability list"

[[source]]
path = "claude/commands/backlog.md"
line = 31
claim = "a sixth capability list"

[[source]]
path = "claude/skills/backlog-clear/SKILL.md"
line = 49
claim = "a seventh capability list"

[[source]]
path = "tomlctl/src/cli/dispatch/tests/carrier_capabilities.rs"
line = 29
claim = "a test that exists only to keep implement's list inside apply's"

[[source]]
path = "tomlctl/src/cli/dispatch/tests/carriers.rs"
line = 185
claim = "carrier-to-skill invocation map that a new pre-flight skill must join"

[[source]]
path = "CLAUDE.md"
line = 51
claim = "root CLAUDE.md points at a carrier's step 3 for the capability list, a pointer the restructure moves"

[[source]]
path = "CLAUDE.md"
line = 67
claim = "root CLAUDE.md names claude/commands/implement.md step 3 as the capability owner"

[[source]]
path = "claude/workflows/implement-milestone.js"
line = 173
claim = "the Workflow restates tomlctl's path ownership rule (fileKey, ownerKey, owns, overlaps) and says so in its comment"

[[source]]
path = "tomlctl/src/plan/claims.rs"
line = 22
claim = "tomlctl's one ownership rule: owns, owns_folded, overlaps"

[[source]]
path = "tomlctl/src/plan/emit.rs"
line = 117
claim = "launch-args emits id, executor, needs, after, files and builds per task, with no title and no overlap result"

[[source]]
path = "tomlctl/src/tasks/graph.rs"
line = 341
claim = "overlap_pairs already computes the overlapping pairs not ordered by an edge, using claims::overlaps without case folding"

[[source]]
path = "claude/workflows/plan-investigate.js"
line = 110
claim = "caught, namesNote, matches, fail/errors/escalations and SLUG are copied verbatim across the Workflow scripts"

[[source]]
path = "scripts/shared-blocks.toml"
line = 182
claim = "precedent: a block held identical in non-markdown files, with markers inside block comments"

[[source]]
path = "tomlctl/src/test_support.rs"
line = 157
claim = "marker lines wrapped in /* */ so the unchanged verifier matches them"

[[source]]
path = "tomlctl/src/cli/dispatch/tests/lint.rs"
line = 1077
claim = "a Workflow meta block may not interpolate, so a per-run name cannot come from meta"

[[source]]
path = "claude/workflows/tests/harness.test.mjs"
line = 105
claim = "the harness tests route canned returns by parsing label text, so a label change breaks them"

[[source]]
path = "claude/agents/ui-inspector.md"
line = 72
claim = "ui-inspector carries no teammate-delivery block; every other agent file does"

[[source]]
path = "tomlctl/src/review/cells/mod.rs"
line = 456
claim = "always_at matches one depth only; min_depth filters a lens out of every run below it"

[[source]]
path = "tomlctl/src/review/cells/mod.rs"
line = 426
claim = "a lens is accountable (needs a cell or a waiver) unless it is a candidate with no matched signal"

[[source]]
path = "claude/skills/review-engine/references/compose.md"
line = 33
claim = "intent-fidelity's flow-bound forcing is a prose instruction to the orchestrator, not a catalogue rule tomlctl enforces"

[[source]]
path = "claude/skills/review-lenses/lenses/duplication.md"
line = 28
claim = "the lens's rule of three: two copies are reported only when they encode one fact"

[[source]]
path = "tomlctl/src/review/runs.rs"
line = 96
claim = "--unreviewed leaves out stamps a finished run covers, so earlier milestones' copies read as pre-existing code"

[[source]]
path = "claude/skills/review-lenses/vocabulary.toml"
line = 182
claim = "test-ratio-high counts test declarations per kloc, not test lines against production lines"

[[source]]
path = "tomlctl/src/review/survey.rs"
line = 322
claim = "a detector threshold is an integer or { per_kloc = N }, with no line-share form"

[[source]]
path = "tomlctl/src/tasks/schema.rs"
line = 183
claim = "TaskSpec already carries precedent, close in meaning to the S3 'names what it extends'"

[[source]]
path = "claude/skills/plan-engine/references/write-and-prove.md"
line = 187
claim = "precedent is taught as a file the task follows"

[[source]]
path = "claude/skills/tomlctl/references/tasks-write.md"
line = 94
claim = "accept kinds are forward, falsifier and guard, and the gate runs an entry only when run_by is gate or writes_build is not false"

[[source]]
path = "tomlctl/src/review/reconcile.rs"
line = 166
claim = "reconcile marks a scheduled finding resolved exactly when its task is done and committed"

[[source]]
path = "tomlctl/src/layout.rs"
line = 49
claim = "repo-level flow-data files are registered in one list"

[[source]]
path = "claude/skills/implement-engine/SKILL.md"
line = 102
claim = "Out of scope says the reproduce check is the only vet pass over workers' returns"
```

## The restructure: one pre-flight owner

**Claim 1. The current layout makes this change add each new capability name to two lists, with a test kept only to hold the two in step.** This work adds tomlctl surface: launch-args overlap and titles, the owner record, the catalogue rule that forces lenses on flow-bound runs, and the line-share detector. Each of those is a capability that `/implement` and `/apply` must require. Today that is one edit to `claude/commands/implement.md:27` and the same edit to `claude/commands/apply.md:32`. `tomlctl/src/cli/dispatch/tests/carrier_capabilities.rs:29-57` exists only to catch a missed copy. The same concern also has five other owners: `plan.md:36`, `review-engine/SKILL.md:77` (the engine-side pattern), `review-engine/references/plan-flow.md:37`, `commands/backlog.md:31` and `backlog-clear/SKILL.md:49`. The copies have already drifted. `apply.md` stops at step 6 with no commit-hook check (implement.md step 7), though implement-engine makes apply's commits. *Refuted if* apply's milestone commits are shown to run some other hook check, or if this flow turns out to add no capability name.

**Draft.** Add one small skill, `claude/skills/flow-preflight/SKILL.md`, as the single pre-flight owner. It holds:
- The ordered checks once: tomlctl skill, dialogue skill, capabilities, `AskUserQuestion`, `Workflow`, agent types, commit hooks.
- One table row per engine (plan, implement, apply, review, review-plan, backlog) naming which checks apply and that engine's capability names.
- Apply's row as "implement's names, then these", run as two `--require` calls, so no list ever restates another.
- The stale-binary stop instruction, written once. That makes S14's first half fall out of the move: the doubled clause at `implement.md:27` stops existing.

What moves:
- Each carrier's `## Pre-flight` becomes one line: "Invoke the `flow-preflight` skill and run its `<engine>` row."
- Review-engine's Stage 0 steps 1-2, plan-flow.md §1's capability line and the backlog lists move into the table.
- `carrier_capabilities.rs` is deleted. If a guard is wanted, it becomes a check that every name in the table is in `FEATURES` or `SUBCOMMANDS` (`cli/types/mod.rs:40,311`), which validates names and keeps no two lists in step.
- `carriers.rs:185` gains `flow-preflight` per carrier. Moving the tomlctl and dialogue invocations into the skill also changes that test's expected map.

After the move, a new capability in this work is one table edit. *Refuted if* a carrier cannot invoke a skill before its engine runs. Every carrier already invokes `tomlctl` and `dialogue` that way, so this is the observation to check.

**Sequencing claim.** S11 must land after or with this move. `CLAUDE.md:51` and `CLAUDE.md:67` name "the carrier's step 3" and `claude/commands/implement.md` as the capability owner. Trimming CLAUDE.md first would make it point at an owner that is about to move.

## Extensions, each into an owner that already exists

**S13 overlap: forced edit to `implement-milestone.js` and `plan/emit.rs`.** `implement-milestone.js:173-187` restates `plan/claims.rs:22-42` and its comment says so. Launch-args (`emit.rs:117-128`) should emit, per task, the ids it conflicts with, and the pool should hold task ids instead of path keys. `tasks/graph.rs:341` `overlap_pairs` already computes overlapping pairs, but it uses `overlaps` without case folding, while the Workflow folds case (`fileKey`, js:173). So use `owns_folded` (claims.rs:35) or the pool's behaviour changes. *Refuted if* the harness tests for overlap still pass with the pool driven by the emitted conflicts.

**S13 helpers: extend `scripts/shared-blocks.toml`, with no new check.** The verifier already holds non-markdown files identical by putting each marker line inside `/* */`: block `shipped-gitignore`, `shared-blocks.toml:182`, `test_support.rs:157-159`. The same works in a Workflow script after its `meta`. `lint.rs:1069` needs the file to open with meta, and the harness loader in `harness.test.mjs` only strips `export`. One block (`caught`, `namesNote`, `matches`, `fail`/`errors`/`escalations`, `SLUG`, plus S15's label formatter) goes across the scripts that carry each piece. `review-pipeline.js` lacks `matches` and `SLUG`, so it needs either its own smaller block or to adopt the helpers. ES imports are ruled out: scripts run as AsyncFunction bodies with a top-level `return` (`harness.test.mjs:4-6`).

**S15: the Workflow name cannot carry the stage.** `lint.rs:1077` refuses `${` in meta, so the stage has to come from phase titles, labels and launch args. Every label builder needs data its args lack today:
- `emit.rs:120-126` has no task `title`.
- `reproduce ${u.task}` gets nothing from reproduce-units.
- `plan-prove`'s `milestone ${m.id}` has no milestone title.
- `cell ${cell.id} ${cell.agentType}` has no subject.

The harness tests route canned returns by parsing labels (`harness.test.mjs:105-106,278-280,321,372`). So either keep the id as the label's second token or move those tests to routing on `agentType` and a prompt field. *Refuted if* the Workflow runtime takes a per-launch display name. The planner should check that against the runtime's docs before designing around meta.

**S14 second half: add `claude/agents/ui-inspector.md` to the `research-delivering` block.** It is the only agent file with no delivery text (a count of `SendMessage`/`teammate-message` across `claude/agents/*.md` gives 0 for ui-inspector only).

**S6: make forcing on flow-bound runs one catalogue rule, not a second prose rule.** Intent-fidelity's flow-bound forcing is an orchestrator instruction (`compose.md:33`), and nothing makes a forgotten flag cost a waiver. S6 needs exactly that. The catalogue as it stands cannot say "standard and above, flow-bound only":
- `always_at` matches one depth (`cells/mod.rs:456`).
- `min_depth` removes the lens from every lower-depth run (`:447`), flow-bound or not.

Add one `apply_when` key for flow-bound runs (`APPLY_WHEN_KEYS`, `catalogue.rs:132`) that `pick_lenses` tests against the run's binding. Duplication then becomes accountable, needing a cell or a waiver per `cells/mod.rs:426`. Intent-fidelity's prose rule in compose.md moves onto the same key and is retired. *Refuted if* the proposal already knows the store's slug inside `pick_lenses` and some existing key expresses "flow-bound at standard and above".

**S7: the duplication cell on an `--unreviewed` run cannot see the flow's earlier copies.** `--unreviewed` (`runs.rs:96-100`, `review-engine/SKILL.md:102`) measures only unreviewed stamps. A copy that a reviewed earlier milestone made therefore reads as pre-existing code, and the rule of three (`duplication.md:28`) passes a sibling's second copy. This needs two edits:
- The finder projection gives a duplication cell the flow's first-stamp base, as it already gives `base` to the context-free cell.
- `duplication.md` counts every copy made since that base together.

The rubric stays in `duplication.md` alone.

**S9: run the duplication lens, not a new comparison rubric.** `implement-engine/SKILL.md:102` declares the reproduce check the only vet pass, so S9 edits that line. S9 also adds a step row between "Settle drain" and "Gate". The least new machinery is a one-cell run of the existing `duplication` lens over the milestone's working-tree diff, through `review-pipeline` the way the reproduce check already launches it. Its findings go to fix tasks in the same milestone by the existing apply-row path. Then S7's counting rule and S9's comparison share one owner. *Refuted if* a review run cannot take an uncommitted working-tree diff (`--base HEAD` with the milestone's files as scope). The planner should probe that.

**S8: extend the survey detector.** Add a line-share threshold beside `per_kloc` (`survey.rs:322-328`) and a test-lines-versus-production-lines signal (`vocabulary.toml:182`). Rust in-file `#[cfg(test)]` modules do not match path globs, so a purely path-based share undercounts tomlctl's tests.

**S3 and S5: reuse the task spec.**
- `precedent` (`tasks/schema.rs:192`, taught as "a file the task follows", `write-and-prove.md:187`) is near "what it extends". An `extends` field added beside it, with no stated boundary between the two, puts two near-synonyms in `TaskSpec`. Either redefine `precedent` or retire it.
- "Retires" fits an accept entry with its own `kind` and `run_by = "gate"`. A grep-style check is `writes_build = false`, which the worker runs, not the gate, unless `run_by` is explicit (`tasks-write.md:94`). The existing gate-list path then fails the milestone while the retired thing remains, with no new gate code.

**S1 and S2: one small record module, no new verb group.**
- Register a repo-level `[[items]]` file in `layout.rs:49` and add `tomlctl/src/owners.rs`: schema, append-or-replace by concern, and the entries bearing on a set of files through `claims::overlaps`.
- Reads go through the generic `items list` for the planner, and `plan view --for worker` for the worker.
- S2's write fits `review reconcile` (`reconcile.rs:166-184`), which resolves a finding exactly when its fix task is committed.
- S1's write rides an existing plan verb (approve or the stamp). The planner picks which one.

Both writes call the one module. A full backlog-style group (`tomlctl/src/backlog/` is about 17k lines) is the weight to avoid.

## Coverage

**Read in full:** `CLAUDE.md`, `claude/commands/{implement,apply,plan,review}.md`, `claude/workflows/implement-milestone.js`, `claude/skills/implement-engine/SKILL.md`, `tomlctl/src/cli/dispatch/tests/carrier_capabilities.rs`.

**Read in part:** the other five Workflow scripts' helpers and labels; `harness.test.mjs` (loader and label routing); `lint.rs` (Workflow-script check); `carriers.rs`; `claims.rs`; `emit.rs` (launch-args); `graph.rs` (overlap_pairs); `cells/mod.rs` (pick_lenses); `survey.rs` (detector parse); `vocabulary.toml` (health signals); `duplication.md`; `test-pruning.md`; `intent-fidelity.md`; `compose.md:33`; `runs.rs` (flags); `reconcile.rs`; `tasks/schema.rs`; `write-and-prove.md` §3; `review-engine/SKILL.md` Stage 0; `run-milestone.md` §1; `shared-blocks.toml`; `verify-shared-blocks.sh`; `layout.rs`; `ui-inspector.md`.

**Alternatives ruled out:**
- *Binary-side capability bundles.* A stale binary carries a stale bundle and passes, which defeats the check's purpose.
- *Shared-block copies of the pre-flight.* The per-engine lists differ, and copies are what S12 removes.
- *Each engine owning its own pre-flight.* Apply needs implement's list before it schedules, so the list would be copied or cross-read.
- *Pre-flight text in the `tomlctl` or `dialogue` skill.* The tool, agent-type and hook checks are neither skill's concern.
- *A generator or ES imports for the Workflow helpers.* That adds a part, and the scripts cannot import.
- *A dedicated `tomlctl owners` verb group.* Too heavy for the record's two writers and two readers.

**Not settled here (left to the planner):**
- Whether the Workflow runtime takes a per-launch name.
- Whether a review run takes a working-tree diff.
