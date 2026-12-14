Verdict: No carrier `--require` list and no hook needs anything W1, W4 or W7 removes (`tomlctl/src/cli/types/mod.rs:40` FEATURES set against the 107 required names). Text callers in the v2 set do still use these cuts, and each must go before its cut: review-v2-engine stage 0 (`claude/skills/review-v2-engine/SKILL.md:79-91`), approve step 6 (`claude/skills/plan-v2-engine/references/approve.md:214-220`), the two-control-probe check, test-bootstrap, /backlog, and glimpse's library imports. Two binary-side orders also matter: `LENS_KEYS` in `tomlctl/src/review/catalogue.rs:121` changes after the 26 lens files lose `v1_category`, and `FindingStatus::Exported` (`tomlctl/src/review/fields.rs:130`) is cut only after jiggly-exploring-robin's store is gone.

```toml sources
read_at = "86f3e39f52ed4e788c854f094a322032594d8ce6"
dirty = []

[[source]]
path = "claude/commands/implement-v2.md"
line = 30
claim = "/implement-v2's capability --require list; none of the cut features appear in it"

[[source]]
path = "claude/commands/apply-v2.md"
line = 33
claim = "/apply-v2's capability --require list; none of the cut features appear in it"

[[source]]
path = "claude/commands/plan-v2.md"
line = 36
claim = "/plan-v2's capability --require list; none of the cut features appear in it"

[[source]]
path = "claude/commands/review-plan-v2.md"
line = 35
claim = "/review-plan-v2's capability --require list, plus its markdown-mode envelope, sync-v1, import and v1 /review-plan merge steps (lines 29, 37, 46, 48, 58, 85, 153)"

[[source]]
path = "claude/skills/review-v2-engine/SKILL.md"
line = 79
claim = "stage 0 step 3: flow-contract-flow-context envelope (flow-bootstrap, flow envelope); step 4 runs review sync-v1 (line 83); step 6 runs task-store import-plan (line 91); capability lists at lines 75 and 87"

[[source]]
path = "claude/commands/review-v2.md"
line = 33
claim = "/review-v2 invokes flow-contract-flow-context at stage 0"

[[source]]
path = "claude/commands/optimise-v2.md"
line = 24
claim = "/optimise-v2 invokes flow-contract-flow-context and builds the envelope"

[[source]]
path = "claude/skills/review-v2-engine/references/measurement.md"
line = 11
claim = "measurement reads review stats --outcomes, sync-v1, export-v1 and v1_category"

[[source]]
path = "claude/skills/review-v2-engine/references/survey.md"
line = 73
claim = "store-check runs import-plan --dry-run and tasks check --plan; format-contract and break-set-baseline rows at lines 74 and 78"

[[source]]
path = "claude/agents/review-surveyor.md"
line = 31
claim = "the surveyor's store-check runs tasks import-plan --dry-run and tasks check --plan"

[[source]]
path = "claude/skills/review-v2-lenses/checks/two-control-probe.md"
line = 16
claim = "a kept check loads flow-contract-plan-output-format's references/acceptance-probing.md"

[[source]]
path = "claude/skills/plan-v2-engine/references/approve.md"
line = 214
claim = "approve step 6 runs flow record (line 214) and flow render-progress-log (line 220)"

[[source]]
path = "tomlctl/src/flow/doctor.rs"
line = 357
claim = "flow doctor checks execution-record-exists; /plan-v2 and plan-v2-engine run flow doctor"

[[source]]
path = "tomlctl/src/flow/init.rs"
line = 568
claim = "init seeds the execution record, which plan open reaches through init_flow"

[[source]]
path = "claude/commands/test-bootstrap.md"
line = 77
claim = "test-bootstrap loads flow-contract-vet-research, whose step 6 writes vet_events with array-append (SKILL.md:16)"

[[source]]
path = "claude/commands/backlog.md"
line = 140
claim = "/backlog reads plansDirectory, runs flow init (line 143) and tasks render (lines 158 and 165), and promotes with --to (line 91)"

[[source]]
path = "claude/skills/backlog-capture/SKILL.md"
line = 303
claim = "the backlog-capture seed-flow recipe runs flow init and triage --promote --to"

[[source]]
path = "claude/skills/flow-contract-task-store/SKILL.md"
line = 478
claim = "the kept task-store skill's recovery recipe runs integrity refresh and documents the import-plan fields"

[[source]]
path = "glimpse/src/actions.rs"
line = 11
claim = "glimpse imports STATUS_COMPANIONS"

[[source]]
path = "glimpse/src/model.rs"
line = 22
claim = "glimpse's snapshot model reads plan_path, policy (line 25) and the execution record (line 232)"

[[source]]
path = "glimpse/src/ledger.rs"
line = 28
claim = "glimpse's ledger browser maps the optimise and plan-review kinds onto tomlctl::LedgerKind"

[[source]]
path = "glimpse/src/source/scan.rs"
line = 19
claim = "the glimpse fingerprint array length is SNAPSHOT_INPUTS.len(), which includes execution-record.toml (tomlctl/src/lib.rs:74)"

[[source]]
path = "glimpse/src/hook.rs"
line = 283
claim = "the only tomlctl call on glimpse's hook path is record_agent (agents record, kept)"

[[source]]
path = ".claude/settings.json"
line = 29
claim = "hooks run only python3 and the glimpse hook; plansDirectory is set here"

[[source]]
path = "tomlctl/src/review/catalogue.rs"
line = 121
claim = "v1_category is in LENS_KEYS, and parse_entry's f.only(allowed) (line 1926) rejects any frontmatter key not listed"

[[source]]
path = "tomlctl/src/review/store.rs"
line = 899
claim = "binding_from_toml rebuilds [[cells.bound]] from named keys only, so a store's v1_category is tolerated on read"

[[source]]
path = "tomlctl/src/review/store.rs"
line = 1152
claim = "finding_status refuses any status not in FINDING_STATUSES, so removing Exported makes a store holding an exported row unreadable"

[[source]]
path = "tomlctl/src/review/fields.rs"
line = 130
claim = "Exported is a FindingStatus variant"

[[source]]
path = "tomlctl/src/plan/request.rs"
line = 285
claim = "plan request reads the row field acceptance, a markdown-derived row field D3 strips"

[[source]]
path = "tomlctl/src/plan/view.rs"
line = 832
claim = "plan view prints deps_note (line 832) and acceptance (line 835)"

[[source]]
path = "tomlctl/src/plan/open.rs"
line = 128
claim = "plan open reads context.toml plan_path to recognise a flow it opened"

[[source]]
path = "docs/ideas/consolidation/survey-3-tomlctl.md"
line = 244
claim = "the 30 to 31 capabilities proposed for the cut, and the verb verdicts"
```

## Answer

- **Capabilities.** None of the 31 candidate features (S3 §4, `reconcile_counts` included) is among the 107 names that the survivor files require: the four carriers, review-v2-engine `SKILL.md:75,87` and `plan-flow.md:37`. The `inputs_plan_ledger` and `tasks_ready_checkpoint` names that are required stay. The `plan` ledger kind survives D7, and `--checkpoint` survives until the rename.
- **Hooks.** Only `python3` and the glimpse hook run. The hook calls `tomlctl::record_agent` alone (`glimpse/src/hook.rs:283`), and `agents record` is kept, so nothing in the hooks blocks a cut.
- **Last callers in text.** The removals below are blocked by text that is live machine-wide the moment it is saved, through the config-dir links. Each edit must land before its cut, and a text edit can go out ahead of the binary.
  1. review-v2-engine stage 0 and the 3 review carriers block `flow-bootstrap`, `flow-contract-flow-context`, `flow envelope` and `flow_envelope_build`. They also block `sync-v1`, `import-plan`, `check --plan` and `flow-contract-plansdirectory-prompt`.
  2. `approve.md` step 6 blocks `flow record` and `render-progress-log`.
  3. The `two-control-probe` check blocks `flow-contract-plan-output-format`, because it needs `references/acceptance-probing.md` moved.
  4. `test-bootstrap` → `vet-research` blocks `array-append`.
  5. `/backlog` and `backlog-capture` block `flow init`, `tasks render`, `--promote --to <plan>` and `plansDirectory`.
  6. `flow-contract-task-store` blocks `integrity refresh` and the import, render, batches and train docs.
  7. `measurement.md` blocks `--outcomes` and `v1_category`.
- **Binary-side orders.**
  - Drop the execution-record check in `flow doctor` no later than `plan open`/`init` stop seeding the record. Otherwise `/plan-v2` sees `execution-record-exists` fail on new flows.
  - Remove `LENS_KEYS`' `v1_category` only after the 26 lens files lose that key. The old binary accepts a missing key; the new one refuses a present one.
  - Remove `Exported` only after jiggly-exploring-robin's store is deleted (it is the only store holding an `exported` row).
  - Change the ledger facade, `STATUS_COMPANIONS` and `SNAPSHOT_INPUTS` in the same commit as glimpse, because workspace clippy compiles both.
  - D3's row strip must keep or move `acceptance`/`deps_note`, which `plan request` and `plan view` read.
- **Other repos.** They hold no `exported`, `exported_as`, `export_ledger`, `v2_ref`, `plan_section` or `anchor_*` data, and no `.claude/review-lenses/` layer. They do hold `v1_category` in `[[cells.bound]]` (71, 71, 197, 19 and 24 occurrences), which the reader drops without error. So with the orders above, no W1, W4 or W7 cut breaks them before the rename.

## Findings

- **Library/API or file**: `claude/skills/review-v2-engine/SKILL.md:79` stage 0 steps 3, 4 and 6
- **Source**: file:line read; `rg "flow-contract-flow-context|sync-v1|import-plan"` over the v2 set
- **Evidence-grade**: high
- **Finding**: All 3 review carriers reach v1 through stage 0. Rewrite stage 0 (one `flow resolve`, own `<scope>` rule, no sync-v1, no import) before cutting any of the pieces below.
- **Details**: Step 3 invokes `flow-contract-flow-context`, which dispatches `flow-bootstrap` (`flow-context/SKILL.md:8`), and that runs `flow envelope`. Step 4 runs `review sync-v1` (line 83). Step 6 runs the task-store auto-import. Carrier-side copies are in `review-v2.md:33`, `optimise-v2.md:24` and `review-plan-v2.md:29,37,46,48,58,153`; the last of these reads the v1 `/review-plan` Step 4 merge and the `plansdirectory-prompt` skill. `measurement.md:24` and `plan-flow.md:42` also name sync-v1. The pieces are `flow-bootstrap`, `flow-contract-flow-context`, `flow-contract-plansdirectory-prompt`, `flow envelope` (`flow_envelope_build`), `review sync-v1`, `tasks import-plan` and `review-plan.md`.
- **Counter**: The finding fails if stage 0 already resolves without the envelope somewhere I did not read; lines 75-91 were read in full and show it does not.
- **Instances**: review-v2-engine/SKILL.md:79,83,91,170; commands/review-v2.md:33; optimise-v2.md:24; review-plan-v2.md:29,37,46,48,58,85,153; references/plan-flow.md:41-42; references/measurement.md:24. Sweep strings: `flow-contract-flow-context`, `envelope`, `sync-v1`, `import-plan`. Complete for claude/.
- **Impact on plan / report**: This is the first W1 task. Every W4 skill or agent cut, and the W7 `flow envelope`/`sync-v1`/`import-plan` cut, depends on it.

- **Library/API or file**: `claude/skills/review-v2-lenses/checks/store-check.md:22` and `claude/agents/review-surveyor.md:31`
- **Source**: file:line read; `survey.md:73,83`
- **Evidence-grade**: high
- **Finding**: The plan-family surveyor checks still run `tasks import-plan --dry-run` and `tasks check --plan`, and they list `format-contract` and `break-set-baseline`. Rewrite them in flow terms before W7 cuts the two verb forms and W4 cuts the two checks.
- **Details**: `survey.md:73-78,84-85,116` holds the check rows. `review-plan-v2.md:85-86` reads the `STORE CHECK`/`FORMAT CONTRACT`/break-set fences. `format-contract.md:17` loads `flow-contract-plan-output-format`. `plan-structure.md:59` names `tasks render`, in prose only.
- **Counter**: The finding fails if a flow-mode run never reaches these lines; `survey.md:83` shows flow mode already substitutes `plan check`/`tasks check`, so only markdown mode, which W1 drops, uses them.
- **Instances**: survey.md:73,74,78,83-85,116; review-surveyor.md:31; store-check.md:22,67; format-contract.md (whole); break-set-baseline.md (whole); review-plan-v2.md:85-86. Complete.
- **Impact on plan / report**: Same W1 milestone as the plan-family flow-only rewrite.

- **Library/API or file**: `claude/skills/review-v2-lenses/checks/two-control-probe.md:16`
- **Source**: file:line read; `ls claude/skills/flow-contract-plan-output-format/references/` → `acceptance-probing.md`
- **Evidence-grade**: high
- **Finding**: A kept check loads its method from a skill that W4 cuts. Move `acceptance-probing.md` into the check or into review-v2-lenses before W4 deletes `flow-contract-plan-output-format`.
- **Details**: Step 1 says the probing method, traps, helper and verdict table are that skill's `references/acceptance-probing.md`. The check also names `plan_section`/`anchor_*` and `## Verification Commands` (W1 field drops).
- **Counter**: The finding fails if a copy of the probing method already exists under review-v2-lenses; the sweep for `acceptance-probing` found none.
- **Instances**: two-control-probe.md:16. Complete (sweep `acceptance-probing|plan-output-format`).
- **Impact on plan / report**: W1 task, plus an ordering edge to the W4 skill cut.

- **Library/API or file**: `claude/skills/plan-v2-engine/references/approve.md:214`; `tomlctl/src/flow/doctor.rs:357`; `tomlctl/src/flow/init.rs:568`
- **Source**: file:line read
- **Evidence-grade**: high
- **Finding**: Approve step 6 calls `flow record` and `flow render-progress-log`, and `flow doctor` (run by `/plan-v2` and `plan-v2-engine/SKILL.md:94`, `elaborate.md:73`) checks `execution-record-exists`. Delete step 6 before cutting those verbs, and drop doctor's record checks in the same change that stops `init`/`plan open` seeding the record.
- **Details**: `bootstrap_execution_record` is called at init.rs:568, and `plan open` reaches it through `init_flow`. Doctor builds its `execution-record-exists`/`-sidecar` checks at doctor.rs:357-403. Snapshot and glimpse read the record (`SNAPSHOT_INPUTS`, `tomlctl/src/lib.rs:74`; `glimpse/src/model.rs:232`), so D1's snapshot `record` field goes with glimpse.
- **Counter**: The finding fails if doctor reports a missing record as a warning only. I did not read how doctor's exit code weighs `ok:false` here, so whether a missing record merely shows up or actually fails the check is unconfirmed.
- **Instances**: approve.md:214,220; plan-flow.md and intent-fidelity.md name `flow record` in prose only; doctor.rs:357-403; init.rs:329,568. Complete for callers.
- **Impact on plan / report**: Doctor revision and init seeding share a W7 task; the approve.md edit is W1.

- **Library/API or file**: `claude/commands/backlog.md:140` and `claude/skills/backlog-capture/SKILL.md:303`
- **Source**: file:line read
- **Evidence-grade**: high
- **Finding**: Seed-flow promotion and the render check in the kept `/backlog` call `flow init`, `tasks render` (`--check` and write) and `triage --promote --to <slug>` over a plan stub, and they read `plansDirectory`. Apply D8 there before W7 cuts the `flow init` CLI and `tasks render`, and before W4 removes `plansDirectory`.
- **Details**: The calls are `backlog.md:91,140,143,158,165` and `backlog-capture/SKILL.md:272,303-308,437`. The binary's only other `plansDirectory` reader is `flow/find_plans.rs` (W7 cut), which defaults to `docs/plans/` when the key is absent, so dropping the setting breaks no kept verb. `backlog reconcile --adopt` prints `render_needed` (S3 §1), so revise it alongside.
- **Counter**: The finding fails if `/backlog` is not in the kept set; S3 §0 lists it as a survivor.
- **Instances**: backlog.md:91,122,140,143,158,165; backlog-capture/SKILL.md:272,303,305,308,437; tomlctl/references/backlog.md, backlog-reconcile.md (docs). Complete.
- **Impact on plan / report**: Assign the D8 task before the W7 `flow init`/`tasks render` cut.

- **Library/API or file**: `claude/commands/test-bootstrap.md:77`
- **Source**: file:line read; `flow-contract-vet-research/SKILL.md:13-16`
- **Evidence-grade**: high
- **Finding**: `/test-bootstrap` writes `[[vet_events]]` with `array-append` through `flow-contract-vet-research`. The D11 fold into `test-bootstrap.md` has to drop that write before W7 cuts `array-append` and W4 cuts the skill.
- **Details**: Nothing else in the v2 set calls `array-append` (sweep: only tomlctl references and this skill). The skill also cites `flow-contract-ledger-schema` (line 23).
- **Counter**: The finding fails if test-bootstrap no longer invokes the skill; line 77 shows it does.
- **Instances**: test-bootstrap.md:77; flow-contract-vet-research/SKILL.md:13,16,19,23. Complete.
- **Impact on plan / report**: Order the W4/W7 tasks so the fold lands before both cuts.

- **Library/API or file**: `tomlctl/src/review/catalogue.rs:121` (`LENS_KEYS`) and `parse_entry` at :1926
- **Source**: file:line read; `rg -l '^v1_category' claude/skills/review-v2-lenses .claude/review-lenses` → 26 files
- **Evidence-grade**: high
- **Finding**: `parse_entry` refuses any frontmatter key that is not allowed. So once `v1_category` leaves `LENS_KEYS`, any lens still carrying it fails the catalogue on every machine running that binary. The 26 lens files therefore lose the key first or in the same commit, and the binary is reinstalled only after that.
- **Details**: The old binary accepts a lens with no `v1_category` (`table.get` → `None` at :1877). `content_hash` (:1500) hashes versioned sections only, so recorded `[[cells.bound]].hash` values do not change. Other readers in text are `measurement.md:88`, `compose.md:117` and `review-v2-lenses/SKILL.md:58`. `[[cells.bound]].v1_category` in stores is read through `binding_from_toml` (store.rs:899), which ignores it. No other repo has `.claude/review-lenses/`.
- **Counter**: The finding fails if `f.only` only warns; I did not read `Front::only`'s body, only the call site, but the catalogue gate in `cli::dispatch::tests` would show the error either way.
- **Instances**: 26 lens files (sweep `^v1_category`), catalogue.rs:121,255,375,425,489,1244,1335,1875; store.rs:196,905,915; cells/append.rs:111; export.rs. Complete for the code.
- **Impact on plan / report**: The README's one-commit rule holds, and the reinstall has to come after that commit.

- **Library/API or file**: `tomlctl/src/review/fields.rs:130` (`FindingStatus::Exported`), `store.rs:1152` (`finding_status`)
- **Source**: file:line read; `rg --no-ignore -o '"exported"' .claude/flows -g review-v2.toml` across all 8 repos
- **Evidence-grade**: high
- **Finding**: An unknown finding status is a read error. Removing `Exported` therefore makes any store holding such a row unopenable. Only `.claude/flows/jiggly-exploring-robin/review-v2.toml` holds one (29 rows), so cut the variant, `exported_as`, `export_ledger` and `v2_ref` after W2 files F30/F8 and deletes that flow.
- **Details**: The other 7 repos have zero `exported`, `exported_as`, `export_ledger`, `v2_ref`, `plan_section` and `anchor_*` occurrences in their review stores. Callers in text are `apply-v2-engine/SKILL.md:79,269` (it tells the user to run `export-v1` and `/review-apply`), `measurement.md:11,29,38,88` and `review-v2-engine/SKILL.md:87`. Glimpse's `writer.rs` names `exported` once.
- **Counter**: The finding fails if any other store carries an `exported` row in a form my match missed (for example inline tables); S3 §3.2's looser count claimed matches in v2-verify-early, mid-run-requests and v2-apply, and the `"exported"` string match found none there.
- **Instances**: fields.rs:130,151,162,192; store.rs:1944 (test); apply-v2-engine/SKILL.md:79,269; measurement.md. Incomplete (≥4) for the tomlctl `exported_as` sites, which the gate-pins and W7 sweeps own.
- **Impact on plan / report**: An ordering edge, W2 (delete jiggly-exploring-robin) before the W7 review-field cut.

- **Library/API or file**: `glimpse/src/actions.rs:11`, `glimpse/src/model.rs:22`, `glimpse/src/ledger.rs:28`, `glimpse/src/source/scan.rs:19`
- **Source**: `rg -o 'tomlctl::…' glimpse/src` counted
- **Evidence-grade**: high
- **Finding**: Glimpse compiles against the facade W7 removes. Its edits must share a commit with the tomlctl change, because workspace clippy builds both.
- **Details**:
  - Glimpse imports these: `ledger_read`, `ledger_read_if_changed`, `ledger_scopes`, `ledger_transition`, `ledger_classify`, `ledger_restore_many`, `LedgerKind`, `LedgerRef::{File,Flow}`, `RestoreRow`, `STATUS_COMPANIONS`, `SNAPSHOT_INPUTS` (array length at scan.rs:19), and the snapshot fields `plan_path`, `policy` and `record`.
  - Glimpse keeps `record_agent`, `inputs_*`, the `backlog_*` functions, `flow_list_matching`, `authored_*` and `review_finding`.
  - `inputs` `LEDGERS` (inputs.rs:58) feeds glimpse's v1 inputs targets.
  - The v2 engines use only the `plan` ledger (`implement-v2-engine/references/questions.md:26`) and skip the inputs sweep (`review-v2-engine/SKILL.md:79`).
- **Counter**: The finding fails if glimpse vendors these types itself; the imports above are `tomlctl::` paths.
- **Instances**: actions.rs:11,34; model.rs:22,25,232; diff.rs:65; ledger.rs:28-29; scan.rs:19,32,636; view/items.rs:184-185,857 (test fixture string naming `flow-contract-apply-pipeline`); cli.rs:28,37,253. Incomplete (≥14); S4 lists 34 files.
- **Impact on plan / report**: Matches the README rule "ledger facade with glimpse's ledger views".

- **Library/API or file**: `tomlctl/src/plan/request.rs:285`, `tomlctl/src/plan/view.rs:832`
- **Source**: file:line read
- **Evidence-grade**: high
- **Finding**: D3 lists the row fields `acceptance` and `deps_note` as markdown-derived strips, yet kept plan code reads them. `plan request` (path ownership) reads `row.acceptance`, and `plan view` prints both. Remove those reads in the same change as the strip.
- **Details**: `plan/holders.rs:276-281` constructs `phase_depth`, `heading_depth` and `deps_note`. `plan open` reads the context.toml `plan_path` (open.rs:128); that is not the tasks.toml field, so it is untouched unless context `plan_path` is cut too.
- **Counter**: The finding fails if the strip only stops emitting the fields while the struct keeps them; S3 §3.1 allows either form.
- **Instances**: request.rs:285; view.rs:832,835; holders.rs:276-281; review/reconcile.rs:299 (test fixture text). Incomplete for tasks/ internals.
- **Impact on plan / report**: A D3 task's declared files include plan/request.rs, plan/view.rs and plan/holders.rs.

Coverage: read in full survey-3 §0–4, README.md and plan-input.md, plus review-v2-engine SKILL.md:70–100 and approve.md:205–222. Checks run:
- the 31 cut feature names in FEATURES against the 107 `--require` names in claude/glimpse/scripts/.githooks/xtask;
- a sweep of every W1, W4 and W7 verb, skill, agent and field over the v2 set, which leaves out the 9 v1 commands, the cut flow-contract skills, flow-bootstrap and lumina;
- `tomlctl::` imports in glimpse, and the hook commands in `.claude/settings.json`;
- store-field occurrences in all 8 repos' review stores;
- catalogue key validation, store binding and status reads.

Ruled out:
- Workflow scripts: no reference to any cut.
- `inputs_plan_ledger` and `tasks_ready_checkpoint`: kept.
- The `verification` agent: kept, not a cut.
- `items apply` in flow-contract-user-inputs: a kept verb.
- The agents' `import-plan` mentions: prohibition lists, which W5 owns.
- tomlctl `references/*`: docs that W4 cuts or revises, not callers.
