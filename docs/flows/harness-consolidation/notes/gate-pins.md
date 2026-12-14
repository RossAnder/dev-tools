Verdict: Thirteen gate pins couple this plan's edits into shared commits. The hardest are the `carrier_invokes_required_skills` table (`tomlctl/src/cli/dispatch/tests/skills.rs:1523`), the `forbidden-working-tree-ops` hash (`skills.rs:545`) and the plan-corpus wiring (`.githooks/pre-commit:78`, `scripts/gate-stamp.sh:23`). D21's Workflow name `review-plan` cannot pass `lint.rs:1083`, so it needs a call from the user.

```toml sources
read_at = "86f3e39f52ed4e788c854f094a322032594d8ce6"
dirty = []

[[source]]
path = "tomlctl/src/cli/dispatch/tests/skills.rs"
line = 1523
claim = "carrier_invokes_required_skills: carrier file -> required skills table; unreadable carrier or absent skill dir fails"

[[source]]
path = "tomlctl/src/cli/dispatch/tests/skills.rs"
line = 545
claim = "pinned sha256 of the forbidden-working-tree-ops block, read through scripts/shared-blocks.toml"

[[source]]
path = "tomlctl/src/cli/dispatch/tests/lint.rs"
line = 1083
claim = "a Workflow meta name equal to a claude/commands stem is a failure"

[[source]]
path = "tomlctl/src/cli/dispatch/tests/lint.rs"
line = 42
claim = "command_lint scan set hard-codes skills/review-v2-lenses for lenses/facets/methods/checks"

[[source]]
path = "tomlctl/src/cli/dispatch/tests/lint.rs"
line = 1356
claim = "md_workflow_launches_name_saved_scripts: every Workflow name in markdown must be a script meta name"

[[source]]
path = "docs/ideas/consolidation/README.md"
line = 212
claim = "D21: plan-review becomes review-plan, the rest drop -v2"

[[source]]
path = ".githooks/pre-commit"
line = 78
claim = "hook calls gate plan-corpus on any staged docs/plans/*.md path, deletions included"

[[source]]
path = ".githooks/pre-commit"
line = 12
claim = "hook runs verify-plan-story-blocks.sh unconditionally"

[[source]]
path = "scripts/gate-stamp.sh"
line = 23
claim = "STEPS table includes plan-corpus; COMMAND/ROOTS at :32-33"

[[source]]
path = ".claude/gates.toml"
line = 55
claim = "gates.toml entry for gate-stamp.sh run plan-corpus"

[[source]]
path = "tomlctl/Cargo.toml"
line = 27
claim = "[[test]] target tasks_corpus -> tests/tasks_corpus.rs"

[[source]]
path = "tomlctl/tests/it.rs"
line = 127
claim = "every_test_file_is_a_module_of_this_binary: each tests/*.rs needs a mod line"

[[source]]
path = "scripts/verify-plan-story-blocks.sh"
line = 44
claim = "verifier errors when claude/plugins/lumina-story-blocks is absent"

[[source]]
path = "scripts/shared-blocks.toml"
line = 64
claim = "block carrier sets: tomlctl-for-agents 7 files, research-delivering 13, review-v2-store-writer 7"

[[source]]
path = "tomlctl/src/cli/dispatch/tests/carrier_capabilities.rs"
line = 41
claim = "reads claude/commands/implement-v2.md and apply-v2.md --require lists, checks names against FEATURES/SUBCOMMANDS"

[[source]]
path = "tomlctl/src/cli/dispatch/tests/finding_classes.rs"
line = 16
claim = "DOCUMENTED/PLAN_DOCUMENTED/PROSE pin doc paths, some cut or renamed; unreadable is a failure"

[[source]]
path = "tomlctl/src/cli/dispatch/tests/catalogue.rs"
line = 14
claim = "catalogue_validates loads claude/skills/review-v2-lenses by path"

[[source]]
path = "tomlctl/src/review/catalogue.rs"
line = 121
claim = "LENS_KEYS whitelist includes v1_category"

[[source]]
path = "tomlctl/src/review/catalogue.rs"
line = 2261
claim = "runtime default catalogue root <claude dir>/skills/review-v2-lenses"

[[source]]
path = "tomlctl/src/cli/dispatch/tests/store_guard_gate.rs"
line = 11
claim = "pins array-append as a subcommand and items sweep as allowlisted"

[[source]]
path = "tomlctl/tests/output_options.rs"
line = 2811
claim = "every leaf command in capabilities needs a case and vice versa"

[[source]]
path = "tomlctl/tests/capabilities.rs"
line = 1688
claim = "exhaustive copy of cli::FEATURES; README parity gate at :2707"

[[source]]
path = "tomlctl/src/review/fields.rs"
line = 343
claim = "COMMANDS validates stored [[runs]].command values"

[[source]]
path = "claude/workflows/tests/harness.test.mjs"
line = 42
claim = "loads scripts by file name, keys by meta name; LEDGER constant review-v2.toml at :257"

[[source]]
path = "claude/workflows/tests/visual.test.mjs"
line = 29
claim = "loads implement-v2-visual.js and asserts its meta name at :87"

[[source]]
path = "claude/workflows/plan-v2-review.js"
line = 76
claim = "exact ledger_line check on review-v2.toml; workflow('review-v2-pipeline') at :358"
```

## Answer

- **Decide first.** D21 names the plan-review Workflow `review-plan`, which is also the kept `/review-plan` command's stem. `workflow_script_problems` (`lint.rs:1083`) fails any Workflow meta name that matches a command stem, because a saved Workflow becomes a command of that name. Ask the user for another name. Survey 2's alternatives are `plan-review`, `review-plan-flow` and `plan-review-run`. `review-v2-pipeline` must become `review-pipeline`, never `review`.
- **Edits that must share a commit (in a v2 plan, the same milestone):**
  1. **Carrier rows** (`skills.rs:1523`). Each carrier's row moves with the carrier.
     - W4: delete each v1 command together with its row.
     - W1: drop `flow-contract-flow-context`, plansdirectory, plan-output-format and task-store from the `-v2` rows together with the carrier text.
     - W6: rename the rows with the files. The v1 rows `implement.md`, `review.md`, `optimise.md` and `review-plan.md` must be gone before W6, or they would check the renamed files.
     - Every skill rename (`v2-dialogue`, the `*-engine` skills, the `flow-contract-*` keepers) goes in with its row.
  2. **Shared blocks.** Every carrier of an edited block changes together. For `forbidden-working-tree-ops`, the hash at `skills.rs:545` is repinned in the same commit. That block names `tasks import-plan`, `render`, `batches` and the execution record, so W5 or W7 rewrites it. Three blocks span 7 to 13 agents, which breaks the 3-file task cap, so such an edit is one task or one milestone. Renaming `plan-v2-note-writer` or `review-v2-store-writer` changes the markers in every carrier and the manifest together.
  3. **plan-corpus.** These go together:
     - `docs/plans/` deletion
     - hook trigger `.githooks/pre-commit:77-79`
     - `gate-stamp.sh:23,32-33`
     - `gates.toml:54-56`
     - `tests/tasks_corpus.rs`
     - its `[[test]]` in `tomlctl/Cargo.toml:26-28`
     - the `it.rs:138` exclusion
     - CLAUDE.md lines

     The hook reads deleted paths as staged, so `gate plan-corpus` fires on the deletion. This set must land no later than the `tasks import-plan` cut, since the corpus test calls the importer.
  4. **lumina plugin archive.** It goes with `verify-plan-story-blocks.sh`'s deletion, `.githooks/pre-commit:12`, and the `.claude/gates.toml:63` regex.
  5. **Each verb or feature cut (W7)** goes with all of the following:
     - every ```bash-fenced mention of it (`command_lint`) and every flag-table row (`flag_table_lint`)
     - its `output_options.rs` cases
     - `capabilities.rs:1688` and the README feature list
     - carrier `--require` lists (`carrier_capabilities.rs`)
     - `store_guard_gate.rs` for `array-append` and `items sweep`
     - its integration-test files with their `it.rs` mod lines
     - `skill_states_the_enforced_contract`, which imports `crate::flow` record items

     The new closer and migration verbs need `output_options` cases in their own commit.
  6. **`v1_category`:** `catalogue.rs:121`, the 31 lens files, and the `export.rs` and `append.rs` readers.
  7. **Skill dir renames** go with the test paths in `catalogue.rs:14`, `lint.rs:42`, `finding_classes.rs:16-33` and `carrier_capabilities.rs:41-42`, and with every relative link between skills (`skill_markdown_links_resolve`, 11 files). Missing `lint.rs:42` fails nothing: it silently stops linting the lens dirs.
  8. **Workflow renames** go with `harness.test.mjs`, `visual.test.mjs`, `plan-v2-review.js:358` and every markdown `Workflow({name:` caller (`lint.rs:1356`).
  9. **The store-name constant** (`store.rs:53-59`, `fields.rs:343`, the `review-v2.toml` checks in the Workflows and their tests, and glimpse's fixtures) goes with this repo's store migration and rebuilt sidecars, staged after the last write. The installed binary and config-dir links change the same way for every repo at once (`catalogue.rs:2261`).

## Findings

- **Library/API or file**: `tomlctl/src/cli/dispatch/tests/lint.rs:1083` `workflow_script_problems`; `docs/ideas/consolidation/README.md:212` D21
- **Source**: lint.rs:1066-1086 (comment: "a saved Workflow becomes a command of that name"); survey-2:232,385
- **Evidence-grade**: high
- **Finding**: D21's literal name `review-plan` for the plan-review Workflow fails `workflow_scripts_name_real_agents`, because it is a command stem (`/review-plan`, kept by D14). The plan must ask the user for another meta name.
- **Details**: `md_stems(claude/commands)` holds `review-plan` both before and after W6. The check runs in `dispatch-tests`, which fires on any `claude/workflows/*.js` commit. Survey 2 proposed `plan-review` for the meta name and listed `review-plan-flow` and `plan-review-run` as alternatives, and D21 then overrode it.
- **Counter**: If D21 is read as naming only the script file (`review-plan.js`) and the meta name stays `plan-review`, nothing collides, though the file and meta names then differ.
- **Impact on plan / report**: Raise this as a question in Design before the W6 milestone is written.

- **Library/API or file**: `tomlctl/src/cli/dispatch/tests/skills.rs:1523` `carrier_invokes_required_skills`
- **Source**: skills.rs:1523-1744
- **Evidence-grade**: high
- **Finding**: The test hard-codes 17 carrier file names, each with its required skills. An unreadable carrier is a miss, and so is a required skill with no `claude/skills/<name>/SKILL.md`. Every W1, W4 and W6 edit to a carrier or skill name changes this table in the same commit.
- **Details**:
  - The v1 rows are `implement.md`, `review.md`, `plan-new.md`, `review-plan.md`, `tdd.md`, `optimise.md`, `optimise-apply.md`, `review-apply.md`, `plan-update.md` and `test-bootstrap.md`. They name `flow-contract-*` skills that W4 cuts.
  - The `-v2` rows require `flow-contract-flow-context`. `review-plan-v2.md` also requires plansdirectory-prompt, task-store and plan-output-format, which W1 removes.
  - W6's renamed files reuse the v1 file names, so the v1 rows must be deleted first.
- **Counter**: The test self-skips only when `claude/commands/` is missing entirely, so no partial tree escapes it.
- **Impact on plan / report**: The table edits follow the W1, then W4, then W6 order. `skills.rs` is a hot file, so give it one task per milestone.

- **Library/API or file**: `tomlctl/src/cli/dispatch/tests/skills.rs:545` `blocks_verify_reproduces_shell_hashes`; `scripts/shared-blocks.toml`
- **Source**: skills.rs:408-547; implement-lite.md `forbidden-working-tree-ops` block text; shared-blocks.toml:64-170
- **Evidence-grade**: high
- **Finding**: Any edit to `forbidden-working-tree-ops` needs both implement agents and the repinned hash in one commit. The block names `tasks import-plan`, `render` and `batches`, the `tasks show --with body,files,deps` fetch and the execution record, so W5 or W7 must edit it.
- **Details**:
  - Removing the block from the manifest leaves `carriers_for` empty, so the test needs retargeting to a surviving block rather than mere deletion.
  - `verify-shared-blocks.sh` requires byte parity across each carrier set and fails on a missing file (`:155`).
  - The carrier sets are `tomlctl-for-agents` (7 agents), `research-delivering` (13), `review-v2-store-writer` (7) and `plan-worker-forbidden-ops` (2, which names `import-plan`).
  - Renaming a block (`plan-v2-note-writer`, `review-v2-store-writer`) changes the markers in every carrier and the manifest.
- **Counter**: The finding no longer holds if W5 keeps the block text byte-identical. That is unlikely, since the block's task-store paragraph describes v1 verbs.
- **Instances**: the blocks above, plus the `file-edits` block, which carries the stale Windows/MSYS line (4 files). Sweep: `rg -c 'SHARED-BLOCK:' claude/agents`. Complete.
- **Impact on plan / report**: Exempt shared-block edits from the 3-file cap, or make each one its own single-task milestone step.

- **Library/API or file**: `.githooks/pre-commit:77-79`, `scripts/gate-stamp.sh:23,32-33`, `.claude/gates.toml:54-56`, `tomlctl/Cargo.toml:26-28`, `tomlctl/tests/tasks_corpus.rs`, `tomlctl/tests/it.rs:138`
- **Source**: the hook's `STAGED=$(git diff --cached --name-only)` includes deletions; gate-stamp `command`/`known` exits 2 on an unknown id
- **Evidence-grade**: high
- **Finding**: Deleting `docs/plans/` stages `docs/plans/*.md` paths, and that fires `gate plan-corpus`. The trigger, the step, the gates.toml entry, `tasks_corpus.rs` and its `[[test]]` target must all go in that commit.
- **Details**:
  - If `[[test]]` stays after the file is deleted, cargo fails to load the package, which breaks every cargo gate including clippy.
  - If the step stays, `gate-stamp.sh run` with no ids fails.
  - `tasks_corpus` drives `tasks import-plan`, so cutting that verb (W7) cannot come first.
  - Per CLAUDE.md, a milestone's edit to gates.toml applies only from the next milestone, and `probes.rs:15` reads gates.toml at HEAD. So the removing milestone must not list `gate-stamp.sh run plan-corpus` among its own gates.
- **Counter**: The finding fails if the hook reads the committed hook rather than the working tree. It reads the working tree: `core.hooksPath` is `.githooks`.
- **Impact on plan / report**: This is one task (the README's W2 rule, now pinned), and it is ordered before or with the `import-plan` cut.

- **Library/API or file**: `.githooks/pre-commit:12`; `scripts/verify-plan-story-blocks.sh:44-74`; `.claude/gates.toml:63`
- **Source**: verifier `PLUGIN="$ROOT/claude/plugins/lumina-story-blocks"` with `err "missing required file"` and `exit 1`
- **Evidence-grade**: high
- **Finding**: The hook runs the plan-story verifier on every commit, and the verifier fails once the lumina plugin is gone. The archive commit (W3) must also delete the script, line 12 of the hook, and the `plan-story` alternative in the gates.toml regex.
- **Details**: Hook line 12 runs before any staged-path test. A plan gate written as `bash scripts/verify-plan-story-blocks.sh` would also start failing.
- **Counter**: None found. The script has no skip-when-absent path.
- **Impact on plan / report**: W3 owns the hook line, the script and the gates.toml entry.

- **Library/API or file**: the W7 verb and feature cuts. Pins: `tomlctl/src/cli/dispatch/tests/store_guard_gate.rs:11,19`; `tomlctl/tests/output_options.rs:2811`; `tomlctl/tests/capabilities.rs:1688,2707`; `tomlctl/src/cli/dispatch/tests/carrier_capabilities.rs:41-42`; `tomlctl/src/cli/dispatch/tests/skills.rs:806`; `tomlctl/tests/it.rs`
- **Source**: the pinned files listed above
- **Evidence-grade**: high
- **Finding**: Every verb or feature cut must also edit, in the same commit, the docs and tests that pin it.
- **Details**:
  - `command_lint` and `flag_table_lint` check bash fences and flag-table rows. Inline backtick mentions are not linted.
  - `output_options` needs exactly one case per leaf, both ways.
  - `capabilities.rs` holds an exhaustive copy of `FEATURES` and a parity check against the README.
  - `carrier_capabilities` checks `--require` names against `FEATURES` and `SUBCOMMANDS`.
  - `store_guard_gate` panics if `array-append` or `items sweep` is no longer a subcommand.
  - The test files for the cut verbs (`flow_record`, `tasks_import`, `tasks_render`, `render_progress_log`, `clusters`, `sweep` and others) go with their `mod` lines, or the build or the `it.rs:127` guard fails.
  - `skill_states_the_enforced_contract` imports `crate::flow::{RecordType, TEXT_CAPS…}`, so it is deleted with the record code.
  - The new closer and migration verbs need their `output_options` cases when they land.
- **Counter**: These integration suites are not in the hook; only the full-suite gate runs them. A late fix is therefore possible but leaves an untested commit.
- **Instances**: `it.rs` mod lines 21, 25-34, 48, 79, 89, 105, 107, 112, 116, 118 and 121 cover the verb files W7 cuts. Incomplete: the final list depends on the v2-uses-of-cuts lens.
- **Impact on plan / report**: `it.rs`, `capabilities.rs` and `output_options.rs` are hot files across W7 tasks, so split W7 by verb group with one owner per file.

- **Library/API or file**: `tomlctl/src/cli/dispatch/tests/finding_classes.rs:16-33`; `tomlctl/src/cli/dispatch/tests/catalogue.rs:14`; `tomlctl/src/cli/dispatch/tests/lint.rs:42`; `tomlctl/src/review/catalogue.rs:121,2261`
- **Source**: the files above
- **Evidence-grade**: high
- **Finding**: Several dispatch tests read cut or renamed docs by literal path.
- **Details**:
  - `DOCUMENTED` holds `flow-contract-task-store/SKILL.md` (renamed to `task-store`) and `references/tasks.md`. `PROSE` holds the v1 `review-plan.md`, `review-plan-v2.md`, two cut `flow-contract-*` skills and `review-v2-lenses/checks/store-check.md`. A "not readable" doc fails. A class removed from `src/tasks` (`policy/*`, the drift classes) needs its table rows removed in the same commit.
  - `LENS_KEYS` lists `v1_category`, so the validator and the 31 lens files change in one commit.
  - Renaming `review-v2-lenses` without editing `lint.rs:42` fails nothing: `command_lint` silently stops scanning the lens dirs.
  - The runtime default at `catalogue.rs:2261` must change in the same install window as the config-dir link.
- **Counter**: The finding fails if the rename keeps `review-v2-lenses` as the directory name. It does not: survey 1 §0 renames it to `review-lenses`.
- **Impact on plan / report**: Put the test-path edits in the rename commit, and add a check that the scan set is non-empty per lens dir.

- **Library/API or file**: `claude/workflows/tests/harness.test.mjs:42-46,257`; `claude/workflows/tests/visual.test.mjs:29,87`; `claude/workflows/plan-v2-review.js:76-77,358`; `claude/workflows/review-v2.js:105,140`; `tomlctl/src/review/fields.rs:343`; `tomlctl/src/review/store.rs:53-59`
- **Source**: the files above; the glimpse fixtures at `glimpse/src/view/doc_view.rs:344` and `glimpse/src/source/doc.rs:407`
- **Evidence-grade**: high
- **Finding**: The Workflow renames and the store rename each need one commit.
- **Details**:
  - The node tests load scripts by file name and run them by meta name.
  - `plan-v2-review.js` calls the child pipeline by name and checks the exact `review-v2.toml` ledger line.
  - `COMMANDS` validates the stored `[[runs]].command`, so changing it without migrating this repo's stores makes them fail validation.
  - Sidecars must be re-staged after the last write (the hook's sidecar check).
- **Counter**: `workflow_scripts_logic_passes_under_node` needs `node` on PATH. Without it the test fails rather than skipping.
- **Impact on plan / report**: Workflow renames go with their markdown callers. The store constant goes with the migration verb and this repo's migrated stores.

Coverage: read in full `.githooks/pre-commit`, `scripts/gate-stamp.sh`, `.claude/gates.toml`, `scripts/shared-blocks.toml`, `carrier_capabilities.rs`, `catalogue.rs` and `store_guard_gate.rs`; read the pinning sections of `skills.rs`, `lint.rs`, `finding_classes.rs`, `output_options.rs`, `capabilities.rs`, `it.rs`, both Workflow tests and the consolidation README, plan-input and survey-2. Checks run: rg sweeps for `-v2`, lumina and `flow-contract-` names under `tomlctl/src`, `scripts`, `claude/workflows` and skill links. Ruled out:
- `output_gate.rs`: generic, with no name pins.
- `doc-diff-gate.sh`: reports only, and its lumina line is outside the `gnu-awk-resolver` block.
- Root CLAUDE.md and the tomlctl integration tests that read gate files: no test reads them; they use fixtures.
- Inline backtick verb mentions: `command_lint` ignores them.
