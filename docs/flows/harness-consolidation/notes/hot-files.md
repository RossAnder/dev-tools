Verdict: Split one file before the work begins: `tomlctl/src/cli/dispatch/tests/skills.rs`. Its pinned hash (skills.rs:545), the execution-record contract (skills.rs:806) and the carrier table (skills.rs:1523) are each edited by a different task in W1, W4 and W6. Also split `tomlctl/src/items.rs` into kept and cut halves ahead of W7, and move the review-store and run-dir names into one const before the rename. Every other hot file is a short list or doc. Give each of those one owning task per milestone instead of splitting it.

```toml sources
read_at = "86f3e39f52ed4e788c854f094a322032594d8ce6"
dirty = ["docs/flows/harness-consolidation/brief.md"]

[[source]]
path = "claude/workflows/implement-v2-milestone.js"
line = 13
claim = "The pool starts a task only when no running task holds its files, so tasks that share a file run one after the other rather than conflict"

[[source]]
path = "tomlctl/src/cli/dispatch/tests/skills.rs"
line = 545
claim = "The forbidden-working-tree-ops hash is pinned here and must be repinned when W4 edits the block"

[[source]]
path = "tomlctl/src/cli/dispatch/tests/skills.rs"
line = 806
claim = "skill_states_the_enforced_contract reads flow-contract-execution-record-schema against flow::record_schema, which D1 and W4 cut"

[[source]]
path = "tomlctl/src/cli/dispatch/tests/skills.rs"
line = 1523
claim = "One carrier-to-skill table names flow-contract-flow-context, flow-contract-execution-record-schema, flow-contract-vet-research and every -v2 carrier and engine, and fails if a required skill file is missing"

[[source]]
path = "tomlctl/src/cli/types/mod.rs"
line = 40
claim = "FEATURES is one const array; every verb cut or added edits it"

[[source]]
path = "tomlctl/tests/capabilities.rs"
line = 1687
claim = "The test copies the whole FEATURES list and checks its count; README parity is checked at capabilities.rs:2707"

[[source]]
path = "tomlctl/tests/output_options.rs"
line = 2811
claim = "every_leaf_command_has_a_case: one cases() vec at output_options.rs:581 needs an edit for each leaf verb added or removed"

[[source]]
path = "tomlctl/tests/it.rs"
line = 6
claim = "Every integration test file is a mod line in this one file, so each deleted test file edits it"

[[source]]
path = "tomlctl/src/lib.rs"
line = 64
claim = "lib.rs holds the mod lines for top-level cut modules and the LedgerKind/LedgerRef facade glimpse uses; STATUS_COMPANIONS is re-exported at lib.rs:63"

[[source]]
path = "tomlctl/src/items.rs"
line = 2438
claim = "items.rs mixes parsers kept and used by about 25 modules (parse_ndjson*, row_*, MutationPlan, StaleOp, items_append_minted) with ledger code to be cut (dedup, next-id, status_companions, array_append); unit tests start at 2438"

[[source]]
path = "tomlctl/src/tasks/schema.rs"
line = 115
claim = "Store, from_toml (853) and to_toml (966) carry [policy], plan_path, import fields and checkpoints together"

[[source]]
path = "claude/skills/review-v2-engine/SKILL.md"
line = 79
claim = "Stage 0 steps 3 (envelope), 4 (sync-v1) and 6 (import-plan) sit within about 15 lines, and several W1 concerns edit them"

[[source]]
path = "claude/skills/apply-v2-engine/SKILL.md"
line = 17
claim = "The stale verification-agent claim (17), the v1-flow refusal (79), the v1-carrier warning (248), export-v1 (269) and the flow-closing note (271) all sit in one file"

[[source]]
path = ".githooks/pre-commit"
line = 12
claim = "The lumina verifier (W3) at line 12 and the docs/plans plan-corpus trigger (W2) at 77-78 share the hook"

[[source]]
path = "scripts/gate-stamp.sh"
line = 23
claim = "The plan-corpus step sits in STEPS, COMMAND and ROOTS"

[[source]]
path = "docs/ideas/consolidation/survey-3-tomlctl.md"
line = 366
claim = "The review store filename is copied in six places; the survey advises merging them during the rename"

[[source]]
path = "docs/ideas/consolidation/survey-4-glimpse.md"
line = 161
claim = "glimpse uses LedgerKind/LedgerRef in about 10 non-test files, and removing it is one compile-coupled change"

[[source]]
path = "docs/ideas/consolidation/README.md"
line = 182
claim = "The ordering constraint: tomlctl's ledger facade and glimpse's ledger views change together"
```

## Answer

Hot only matters inside one milestone. The pool starts a task only when no running task holds any of its files, so a shared file makes tasks run one after the other. A file edited in two milestones costs nothing.

**Split first (code):**
1. `tomlctl/src/cli/dispatch/tests/skills.rs` (1,920 lines). Split it into three test modules: `blocks` (hash pin, :12-558), `contracts` (:806 and the ceiling, description and link tests) and `carriers` (:1509-1800). W4 needs all three at once (block repin, v1 carrier removal, the execution-record contract cut), and W1 and W6 edit the carrier table again. The split touches tests only, plus one `mod.rs` line.
2. `tomlctl/src/items.rs` (4,996 lines). Before W7, split it into a kept part (ndjson/row parsers, `MutationPlan`, `StaleOp`, `items_append_minted`, `record_id_high_water`, list/get/apply) and a ledger part (dedup, next-id, add/update/remove, `status_companions`, `array_append`). Three W7 cuts touch it: the items verbs, `array-append`, and `STATUS_COMPANIONS` with the glimpse facade. After the split, each of those deletes a file.
3. The rename milestone. In an earlier, behaviour-preserving task, collapse the six review-store name copies and the run-dir literals into one const in source and one helper in `tests/common`. 20 source files and 45 test files carry them today, and all of them would otherwise join the busiest milestone.

**Don't split; give each one owning task per milestone:**
- Capability lists: `FEATURES`/`SUBCOMMANDS` (cli/types/mod.rs), the copied list in `tests/capabilities.rs`, the README feature block, `tests/output_options.rs` `cases()`, `tests/it.rs` mod lines and the `lib.rs` mod lines. One registry task, run `after` the per-group cut tasks.
- Within each group (`items`, `flow`, `tasks`, `review`), the group's `mod.rs`, `dispatch.rs` and `cli/types/<group>.rs`: one task per group, not one per verb.
- Docs: `review-v2-engine/SKILL.md` with `plan-flow.md` and `measurement.md`, `review-plan-v2.md`, and `apply-v2-engine/SKILL.md`. These are small files with several W1 concerns each, so group tasks by file.
- Gate wiring: `.githooks/pre-commit`, `scripts/gate-stamp.sh`, `.claude/gates.toml` and root CLAUDE.md lines 13, 15, 105 and 109 are shared by W2 and W3. No test reads CLAUDE.md, so every other CLAUDE.md edit can wait for W9.
- `tasks/schema.rs`, and glimpse's ledger cut (22 files, `app.rs` alone has 72 hits) are coupled through compilation, not through file layout. Splitting them gains nothing; order their tasks with `after`, or treat each as its own sub-plan.

## Findings

- **Library/API or file**: `tomlctl/src/cli/dispatch/tests/skills.rs:545` (hash pin), `:806` `skill_states_the_enforced_contract`, `:1509` `carrier_invokes_required_skills`
- **Source**: file read at those lines; `rg -n 'forbidden-working-tree-ops|record_schema' skills.rs`
- **Evidence-grade**: high
- **Finding**: Split skills.rs into blocks, contracts and carriers test modules before W1. Each of its three tests is edited by a different workstream task.
- **Details**: W4's shared-block edit repins `d801124c…` at :545. D1/W4 cut the execution-record skill that :806 reads. The table at :1523-1630 has to drop `flow-contract-flow-context` (W1 review stage 0), the plansdirectory, task-store and plan-output-format skills for `review-plan-v2.md` (W1 plan family), `implement.md` and `flow-contract-vet-research` (W4, D11), and then rename every `-v2` entry (W6). The table also fails when a listed skill's `SKILL.md` is missing, so every skill-cut task has to edit it in the same task. Files: skills.rs, plus new `blocks.rs` and `carriers.rs` beside it, plus `tests/mod.rs`.
- **Counter**: If the plan puts the hash repin, the carrier change and the record-schema cut in different milestones, the split saves nothing, though it is still cheap.
- **Impact on plan / report**: Make it a first-milestone task, or the first task of the W1 milestone with the others `after` it.

- **Library/API or file**: `tomlctl/src/items.rs:2438` (`mod tests`), with kept and cut symbols mixed above it
- **Source**: `rg -n 'crate::items::' tomlctl/src -g '!items.rs'`. About 25 modules import only parsers, `MutationPlan`, `StaleOp`, `items_append_minted` and `record_id_high_water`. `lib.rs:63` re-exports `STATUS_COMPANIONS`, and `cli/dispatch/doc.rs:15` imports `array_append`.
- **Evidence-grade**: medium (which W7 tasks touch items.rs follows from S3 §2's verdicts. The partition itself is a reading of the code, not a trial split.)
- **Finding**: Split items.rs into a kept module and a ledger module before W7, so the ledger cut becomes a file delete instead of three tasks running one after another on one file.
- **Details**: Three W7 cuts edit items.rs. The items-verb cut removes dedup, next-id and add/update/remove. The array-append cut removes `array_append` and `compute_array_append_mutation`. The ledger-facade cut removes `STATUS_COMPANIONS` and `is_terminal_status`, together with glimpse's `actions.rs`. The 2,557 lines of unit tests have to be divided along the same line. Files: items.rs into `items/{mod,ndjson,ledger}.rs`. Imports stay unchanged if `mod.rs` re-exports.
- **Counter**: If the plan merges all three cuts into one items task (S3 counts about −2,000 lines), only that task holds items.rs and the split only reduces diff size.
- **Impact on plan / report**: A split task in the milestone before W7, or the first task of W7 with the three cuts `after` it.

- **Library/API or file**: `tomlctl/src/review/store.rs:53`, `plan/store.rs:33`, `plan/lane.rs:44`, `plan/emit.rs:554`, `plan/claims.rs:124`, `store_guard.rs:145` (store name); `flow/tracking.rs:32` (run dir)
- **Source**: `rg -n 'review-v2\.toml|\.review-v2-runs|\.implement-v2-runs|\.claude/review-v2' tomlctl/src` hits 20 source files; the same in `tomlctl/tests` hits 45 files, the largest being plan_approve.rs (22), review_triage.rs (21) and plan_emit.rs (13)
- **Evidence-grade**: high
- **Finding**: Move the store-name and run-dir consolidation that S3 §7.5 places inside the rename into an earlier, behaviour-preserving task. The rename milestone then edits one const and one test helper instead of 65 files.
- **Details**: The rename milestone already carries the store migration, D3 strips, `[[checkpoints]]`→`[[milestones]]`, the `exported` strip, the unmigrated-repo refusal and every claude/ rename. Its hot tomlctl files are `review/store.rs` and `review/fields.rs` (store name, `COMMANDS`, `Exported`) and `tasks/schema.rs`. Doing the consolidation earlier takes 18+ source files and most of the 45 test files out of that milestone. Files: the 20 source files above, `tests/common/mod.rs`, and the test files that carry the literal.
- **Counter**: If some literals must stay spelled out, for example in fixtures under `tests/fixtures/review_replay/` (a frozen `tracked.txt`), those stay in the rename. Check each test file with `rg` before declaring it.
- **Impact on plan / report**: Adds a pre-rename task. The rename milestone's tomlctl tasks shrink to the const, the migration and the refusal.

- **Library/API or file**: `tomlctl/src/cli/types/mod.rs:40` `FEATURES`, `:320` `SUBCOMMANDS`; `tomlctl/tests/capabilities.rs:1687`, `:2707` (README parity); `tomlctl/tests/output_options.rs:581` `cases()`, `:2811`; `tomlctl/tests/it.rs`; `tomlctl/src/lib.rs:13-36` mod lines
- **Source**: files read at those lines
- **Evidence-grade**: high
- **Finding**: Every verb cut (W1 `sync-v1`/`export-v1`, W7's roughly 30 features) and every verb added (the D2 closer, and the migration call if it is a verb) edits the same five lists. Give them one registry task per milestone, run `after` the group tasks. Don't split them.
- **Details**: The lists are short and one edit shape applies to all of them. Splitting `cases()` or `it.rs` per group would add structure with no later use. `every_leaf_command_has_a_case` only passes once the verb and its case are both gone, so the registry task must start after the group tasks finish (or the plan accepts a red check until it does). The same rule applies at group level: `flow/mod.rs`, `flow/dispatch.rs` and `cli/types/flow.rs` (likewise for tasks and items) should belong to one cut task per group, not one per verb.
- **Counter**: If the engine's task check runs `capabilities` or `output_options` for each group task, a group task fails until the registry task lands. In that case put each group's list edits in its own task, so lists and verbs change together, and accept that those tasks run one after another.
- **Impact on plan / report**: Shapes W1, W7 and the D2 closer's milestone.

- **Library/API or file**: `claude/skills/review-v2-engine/SKILL.md:79-93`, `references/plan-flow.md`, `references/measurement.md`, `claude/commands/review-plan-v2.md`, `claude/skills/apply-v2-engine/SKILL.md:17,79,248,269,271`
- **Source**: `rg -n 'sync-v1|envelope|import-plan|flow-contract|v1|verification' ` over those files; survey-1 §2 per-file lists
- **Evidence-grade**: high
- **Finding**: These are W1's hot docs. Stage 0 resolution, the plan family going flow-only, the sync/export cut, the D2 "don't resolve closed flows" rule, D9 baselines and the verification-agent fix each edit two or three of them. Shape W1's doc tasks by file, not by concern.
- **Details**: review-v2-engine/SKILL.md, at 249 lines, holds steps 3, 4 and 6 within 15 lines. apply-v2-engine/SKILL.md carries the verification claim, the v1-flow refusal, the export-v1 note and the flow-closing note. measurement.md takes both sync-v1 and D9. One task can own `review-v2-engine/SKILL.md` and `plan-flow.md`, another `measurement.md` and the two baseline checks. Lens files `ripple.md` and `test-gaps.md` are hit both by the `v1_category` strip and by the plan-family edit-form rewrite. Give both edits to the `v1_category` task.
- **Counter**: If the plan puts these concerns in separate milestones (the closer after W1, for example), only the W1-internal overlaps remain.
- **Impact on plan / report**: Shapes W1's task split.

- **Library/API or file**: `.githooks/pre-commit:12,77`; `scripts/gate-stamp.sh:23,32-33`; `.claude/gates.toml:55`; `CLAUDE.md:13,15,105,109`
- **Source**: `rg -n 'plan-corpus|docs/plans|verify-plan-story'` over those files; `rg -n 'CLAUDE\.md' tomlctl/src/cli/dispatch/tests tomlctl/tests` finds no test that reads root CLAUDE.md
- **Evidence-grade**: high
- **Finding**: W2's plan-corpus removal and W3's lumina-verifier removal edit the same four files. If both are in one milestone, one task owns the gate wiring. Every other root CLAUDE.md edit (W1, W4, W6) can wait for W9, since no gate reads the file.
- **Details**: CLAUDE.md is 152 lines and has the most mentions across the surveys (36). Holding its text until W9 makes W9 the only multi-concern editor, and W9 needs one task for it. The cost is that a running agent reads outdated CLAUDE.md text until W9 lands.
- **Counter**: If the user wants CLAUDE.md correct at every milestone commit, each milestone needs a CLAUDE.md task, still one per milestone.
- **Impact on plan / report**: Shapes W2, W3 and W9.

- **Library/API or file**: `glimpse/src/app.rs` (4,679 lines, 72 ledger hits) and 21 other glimpse files; `tomlctl/src/lib.rs:64`; `tomlctl/src/ledgers.rs`
- **Source**: `rg -c 'LedgerKind|LedgerRef::(Flow|Scope|File)|Surface::(Review|Optimise|PlanReview)|ledger_(transition|classify|scopes)|STATUS_COMPANIONS|Classify' glimpse/src`. The record/policy pattern hits 20 files and overlaps the ledger set on `view/header.rs`, `view/details.rs`, `runtime.rs`, `flows.rs`, `nav.rs`, `view/mod.rs` and `app.rs`.
- **Evidence-grade**: medium
- **Finding**: glimpse's v1 cut is hot because it is coupled through compilation, not because of file size. Splitting `app.rs` does not make it file-disjoint. Stage it with `after` (UI surfaces, then feeds and watches, then tomlctl's `ledgers.rs` and the lib.rs facade), and put the D1 record/checkpoint-verdict cut after it rather than beside it. `needs-plan` if it is more than one milestone's task chain.
- **Details**: `LedgerKind` sits in about 10 non-test glimpse files and must leave in the same milestone as `ledgers.rs` (README ordering constraint). Removing three `Surface` variants also changes saved state, which is positional (`state.rs:29`). That lies beyond this lens and belongs to whichever lens owns glimpse.
- **Counter**: If keeping the dead enum variants compiles cleanly under the gate's clippy (no `-D warnings`), the stages could land in separate milestones with fewer `after` edges.
- **Impact on plan / report**: Plan A's glimpse milestone becomes a short `after`-chain of wide tasks, not a set of three-file tasks.

- **Library/API or file**: `tomlctl/src/tasks/schema.rs:115` `Store`, `:853` `from_toml`, `:966` `to_toml`
- **Source**: `rg -c 'policy|plan_path|last_import_refs|import_overrides|phase_depth|heading_depth|deps_note' tomlctl/src/tasks` gives schema.rs 105 hits; `rg -c '\bcheckpoints\b'` gives schema.rs 21, plan/milestone.rs 16
- **Evidence-grade**: medium
- **Finding**: The D3 strip, `[[checkpoints]]`→`[[milestones]]` and the W7 `[policy]` cut all rewrite the same `Store`/`from_toml`/`to_toml` functions, so a file split would not separate them. Give schema.rs one owning task and run the readers (`plan/milestone.rs`, `tasks/check.rs`, `tasks/snapshot.rs`, `plan/check.rs`) `after` it.
- **Details**: The Rust field `store.checkpoints` can keep its name while only the TOML key changes in schema.rs, which keeps the readers out of the rename milestone.
- **Counter**: If D3 is deferred to its own schema milestone (one of the brief's open calls), schema.rs is single-concern in each milestone.
- **Impact on plan / report**: no change to the file layout. One owner per milestone.

Coverage: read in full: brief.md, consolidation README.md, plan-input.md, survey-3-tomlctl.md, survey-4-glimpse.md (module and coupling tables), and survey-1 §0-§2 headings and lens rows. Read at the anchors: skills.rs, cli/types/mod.rs, cli/dispatch.rs, capabilities.rs, output_options.rs, it.rs, lib.rs, items.rs (function map), tasks/schema.rs (outline), io.rs, review-v2-engine/SKILL.md, apply-v2-engine/SKILL.md, implement-v2-engine/SKILL.md, implement-v2-milestone.js pool comments, .claude/gates.toml, the pre-commit hook and gate-stamp.sh. Checks run: `wc -l` rankings of tomlctl, glimpse, skill and reference files; `rg -c` sweeps for the store-name, checkpoint, D3-field, glimpse R1/R2 and `v1_category` patterns. Ruled out: `io.rs` (3,889 lines; the W7 flow cut trims only 805-845 and 2022-2150, so one task can own it); `lint.rs` and `finding_classes.rs` (one workstream per milestone); `query.rs` and `output.rs` (generic, kept unchanged); `review/fields.rs` and `review/store.rs` (hot only inside the rename milestone, where finding 3 relieves them); the 26 to 31 `v1_category` lens files (one inseparable edit, one task, per S3 finding 10); the engine and tomlctl reference docs (at most 600 lines each, and the W6 rename partitions them by directory). Not settled here, because sibling lenses own it: whether gates that read the whole tree (`cli::dispatch::tests` runs on any `claude/**/*.md` task) fail a doc task for a sibling's skill cut part-way through a milestone. That belongs to gate-pins.
