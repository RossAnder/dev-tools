Verdict: not as written. Four unactionable points stop milestone D (rows 54, 55, 56 and 57/93), each a file a cut has to touch that no row is allowed to touch. One false premise (D11/D23's positional saved state) misleads row 53 but does not block it.

```toml sources
read_at = "5d07d66177d7cea0d0732cd2120d53552d470fbf"
dirty = []

[[source]]
path = "glimpse/src/state.rs"
line = 122
claim = "saved arrangements are read by surface name from [items.<key>] tables, not by position"

[[source]]
path = "glimpse/src/surface.rs"
line = 80
claim = "Surface::key gives each surface a name key, and from_key looks up by name"

[[source]]
path = "glimpse/src/source.rs"
line = 188
claim = "source.rs matches Feed::Ledger(LedgerRef::File(_)) at lines 188 and 204; it is not in row 54's files"

[[source]]
path = "glimpse/src/ledger.rs"
line = 550
claim = "ledger.rs tests build LedgerRef::File at lines 550 and 556; it is not in row 54's files"

[[source]]
path = "tomlctl/src/capabilities.rs"
line = 515
claim = "a lib test imports crate::dedup::DupTier, and ENUM_VALUES line 35 holds the DupTier 'tier' row"

[[source]]
path = "tomlctl/src/tasks/import_plan.rs"
line = 1278
claim = "import_plan calls crate::flow::execution_record_path, which row 56's record_path.rs deletion removes"

[[source]]
path = "tomlctl/src/flow/mod.rs"
line = 29
claim = "flow re-exports execution_record_path from record_path"

[[source]]
path = "tomlctl/tests/plan_refusals.rs"
line = 52
claim = "tests for render, import-plan and check --plan on a v2 flow, a file that no D row lists"

[[source]]
path = "tomlctl/src/tasks/dispatch.rs"
line = 477
claim = "refuse_v2_flow, which row 57 deletes, is what plan_refusals.rs tests"

[[source]]
path = ".claude/gates.toml"
line = 45
claim = "the dispatch-tests files form runs cargo test --lib for any tomlctl/src path, so the whole lib test target must compile"

[[source]]
path = "claude/skills/tomlctl/references/backlog.md"
line = 499
claim = "prose names items add|update|apply (499) and flow stale (583), and row 61 is not asked to change it"

[[source]]
path = "claude/skills/tomlctl/references/agents.md"
line = 193
claim = "prose names tomlctl items add | update | apply, and row 62 is not asked to change it"
```

## Unactionable

1. **Row 54: the accept check can't pass inside the row's files.** The check `! rg -q -w ... -e 'LedgerRef::File' glimpse/src` also matches `glimpse/src/source.rs:188` and `:204` (`Feed::Ledger(LedgerRef::File(_))` arms) and `glimpse/src/ledger.rs:550` and `:556` (the test `fixture()` and `by_path()` helpers). Neither file is in row 54's list, and the row says "Touch no file outside this task's files". Row 53 owns both files, but its Detail says "--once --ledger, LedgerRef::File and the review-ledger fixture are row 54's", so 53 leaves them alone. The worker has to either break the constraint or fail the check. A related point: the Action says to drop the fixture, but the files list marks `glimpse/tests/fixtures/review-ledger.toml` as `edit`, and `ledger.rs`'s `fixture()` loads fixtures from that directory.

2. **Row 55: deleting `dedup.rs` breaks the tomlctl lib test target, and no row fixes it.** `tomlctl/src/capabilities.rs:515` has `use crate::dedup::DupTier;` inside `enum_values_match_value_enum_variants`, and `ENUM_VALUES` (line 35) holds `("tier", &["A","B","C"]) // DupTier`. Row 55's files don't include `capabilities.rs`. Row 55's Detail gives FEATURES and SUBCOMMANDS to row 63, but row 63's files are only `cli/types/mod.rs`, `tests/capabilities.rs`, the README and `tests/output_options.rs`. Row 56 owns `capabilities.rs` but is never told about DupTier, and it needs only row 65, so the plan does not order it before or after 55. The dispatch-tests files form in `.claude/gates.toml` runs `cargo test --lib` for any `tomlctl/src/**` change, so row 55's task check fails to compile. So does every later tomlctl/src task check, until someone edits `capabilities.rs`. The plan doesn't say who.

3. **Row 56: deleting `record_path.rs` breaks the build before row 57 runs.** Row 56 deletes `tomlctl/src/flow/record_path.rs`, whose `execution_record_path` is re-exported at `flow/mod.rs:29`. `tomlctl/src/tasks/import_plan.rs:1278` still calls `crate::flow::execution_record_path`. Row 57 deletes that file, but 57 needs 56, and 56 may not touch `import_plan.rs`. Row 56's task check (`cargo clippy --workspace --locked`) fails. The worker has to guess between keeping `record_path` alive for row 57 to remove and editing a file outside its list. The plan settles neither.

4. **Rows 57 and 93: no row owns `tomlctl/tests/plan_refusals.rs`.** The file tests `render_is_refused_on_a_flow_with_a_plan_toml`, `import_plan_is_refused_on_a_flow_with_a_plan_toml` and `check_plan_skips_render_drift_on_a_flow_with_a_plan_toml` (lines 52-67), through a helper that passes bare `["render"]`, `["import-plan"]` and `["check","--plan"]`. Row 57 deletes those verbs and `refuse_v2_flow` (`tasks/dispatch.rs:477`), so all three tests fail or stop meaning anything. The file is in neither row 57's list nor row 93's Expected deletions or edits. Row 93's accept regex doesn't catch it, because the helper adds the `"tasks"` token. The milestone gate's full suite would fail on a file no worker may edit.

## False premises

1. **D11 (row 53) and D23's "If false" assume the saved state is positional.** D11 says "Saved state is positional in Surface::ALL, so removing variants would misapply arrangements". D23's "If false" says "the saved state's positions need no remap". In `glimpse/src/state.rs:122-128`, arrangements are read by name: `items.get(surface.key())` over `[items.<key>]` tables. `surface` is read with `Surface::from_key` (`state.rs:121`; `surface.rs:80-94` maps names such as `"review"`, `"backlog"` and `"plan"`). Removing variants makes the removed surfaces' tables unreadable and leaves the kept ones on their own surfaces, with no remap. This doesn't block the row. But row 53's accept text, "a saved state written with the seven-surface order", describes an ordering the file format doesn't have. The worker should write that test as a state holding `[items.review]` and `[items.backlog]` tables, and expect no remapping code to be needed.

## Gaps seen, not counted

- Row 61 owns `claude/skills/tomlctl/references/backlog.md`, which still names `items add|update|apply` at line 499 and `flow stale --threshold` at line 583. Row 62 owns `references/agents.md`, which names `tomlctl items add | update | apply` at line 193. Neither row is asked to change these. They are prose, not fenced commands, so `command_lint` won't fail, but they will name cut verbs after D.
- `render_needed` also appears in `tomlctl/README.md` and `claude/skills/tomlctl/SKILL.md`. Row 61's check doesn't scan them, and rows 63 and 65 aren't asked to remove it.
- Row 63's FEATURES check lists 16 names. FEATURES also holds `fingerprint`, `next_id_bare`, `id_prefix`, `items_apply_expect`, `orphans_instances`, `flow_init` and `flow_record_row_task`. The Detail ("verify ... against the code first") leaves the call to the worker, and the guard tests settle it, so this doesn't stop the row.

## Premise probes (run at HEAD)

- Row 53, every glimpse file naming a v1 ledger kind is in the row: exit 0, holds. `Self::ALL.get(i)` in surface.rs: exit 0, holds.
- Row 54, `pub(crate) record: Vec<RecordEntry>` in model.rs: exit 0, holds.
- Row 55, at after:66, no harness file runs a cut items verb: fails today, only because of `claude/skills/flow-contract-task-store/SKILL.md:478` (`tomlctl integrity refresh`), which row 66 removes. It holds as scheduled. catalogue.rs LedgerKind count ≤ 4: exit 0, holds.
- Row 56, both premises: exit 0, hold.
- Row 57, both premises: exit 0, hold.
- Row 58, both premises: exit 0, hold.
- Row 59, no v1_category in lens files: exit 0, holds.

## Check commands (worker-run, read-only; all run at HEAD)

Each of these is a forward check and should fail before the change. Every one exited 1 at HEAD, so each tells the before state from the after state:

- 53: the `! rg -q -e 'LedgerKind' ...` check printed nothing, rc=1.
- 54: the `! rg -q -w -e 'RecordEntry' ...` check, rc=1. After row 54 it still matches source.rs and ledger.rs (point 1).
- 55a: the module-absence check, rc=1. 55b: the `! rg -q -e 'LedgerKind' ... tomlctl/src` check, rc=1. The matches today are items/mod.rs, items/ledger.rs, lib.rs, ledgers.rs, review/export.rs, review/sync.rs and review/catalogue.rs. Rows 58 and 59 clear the review ones.
- 56a and 56b: rc=1 each.
- 57a and 57b: rc=1 each.
- 58a and 58b: rc=1 each.
- 59: rc=1.
- 60: rc=1.
- 61: rc=1.
- 62: rc=1.
- 63a: rc=1. All 16 names are present once each in cli/types/mod.rs.
- 64a, 64b: rc=1. 64c: `bash scripts/gate-stamp.sh command plan-corpus` printed `cargo test --manifest-path tomlctl/Cargo.toml --test tasks_corpus -- --ignored` and exited 0, so `test $? -eq 2` gave rc=1.
- 65, 66 and 67a: rc=1 each. 67b (`^## \`plan close\``): rc=1.
- 93a: rc=1. It matches 26 test files. `library_facade.rs` and `plan_lifecycle.rs` belong to rows 55, 57 and 60, which list them. It does not see `plan_refusals.rs` (point 4).

I didn't run the gate-run nextest and cargo test checks; those are the gate's.

## Coverage

Read the worker views and the files lists of rows 53-67 and 93. Probed glimpse's surface.rs, state.rs, keys.rs, ledger.rs, source.rs and cli.rs, and tomlctl's flow/mod.rs, capabilities.rs, cli/types/mod.rs, tasks/dispatch.rs and backlog/reconcile.rs. Also probed the tests tree, `.claude/gates.toml`, `scripts/gate-stamp.sh`, `.githooks/pre-commit`, and the tomlctl skill references the rows name. I couldn't check by compiling whether rows 53 and 54 leave glimpse building between rows. Only a glimpse build settles that, and it is the gate's job.
