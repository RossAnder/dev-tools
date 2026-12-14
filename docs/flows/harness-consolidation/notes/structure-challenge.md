Verdict: restructure — put the migration in `xtask`, outside the swept trees; give tomlctl one `layout` module that owns every store, run-dir and command name plus the unmigrated-repo refusal; replace the "stamp the lowest version that suffices" ladders with one required version per store.

```toml sources
read_at = "86f3e39f52ed4e788c854f094a322032594d8ce6"
dirty = []

[[source]]
path = "tomlctl/src/review/store.rs"
line = 53
claim = "STORE_FILE, SCOPE_DIR and RUNS_DIR name the review store, the flow-less dir and the run dir"

[[source]]
path = "tomlctl/src/review/store.rs"
line = 1613
claim = "mutate_minting creates a missing review store from a seed unless no_create is set"

[[source]]
path = "tomlctl/src/review/store.rs"
line = 512
claim = "review to_toml stamps version 2 only when holds_v2_rows, otherwise 1"

[[source]]
path = "tomlctl/src/tasks/schema.rs"
line = 1008
claim = "tasks to_toml stamps the lowest of seven versions the store's keys need"

[[source]]
path = "tomlctl/src/tasks/schema.rs"
line = 865
claim = "tasks from_toml refuses only versions newer than it reads, never older ones"

[[source]]
path = "tomlctl/src/tasks/schema.rs"
line = 1050
claim = "every tasks store write emits [policy], plan_path, last_import_refs and [[checkpoints]]"

[[source]]
path = "tomlctl/src/plan/store.rs"
line = 33
claim = "second copy of the review store file name"

[[source]]
path = "tomlctl/src/plan/lane.rs"
line = 44
claim = "third copy of the review store file name"

[[source]]
path = "tomlctl/src/plan/emit.rs"
line = 554
claim = "review run dir, flow store suffix and scope dir prefix copied again"

[[source]]
path = "tomlctl/src/review/stats.rs"
line = 274
claim = "store file name and scope dir as inline literals in the store walk"

[[source]]
path = "tomlctl/src/store_guard.rs"
line = 145
claim = "owned-store classifier names the scope dir and store file as literals (145, 165)"

[[source]]
path = "tomlctl/src/flow/tracking.rs"
line = 32
claim = "implement run dir constant and the tracked-path list naming every v2 dir (45-48)"

[[source]]
path = "tomlctl/src/review/fields.rs"
line = 343
claim = "COMMANDS lists the -v2 review command names [[runs]].command is held to"

[[source]]
path = "tomlctl/src/plan/claims.rs"
line = 124
claim = "review store path built from a literal"

[[source]]
path = "tomlctl/src/review/catalogue.rs"
line = 2261
claim = "lens catalogue resolves the review-v2-lenses skill dir by literal"

[[source]]
path = "tomlctl/src/agents/correlate.rs"
line = 268
claim = "transcript ledger-line regex names review-v2.toml, matched against the Workflow ledger line"

[[source]]
path = "claude/workflows/review-v2.js"
line = 105
claim = "Workflow emits the ledger line naming review-v2.toml (also 140)"

[[source]]
path = "claude/workflows/plan-v2-review.js"
line = 76
claim = "Workflow validates the exact ledger line naming review-v2.toml"

[[source]]
path = "tomlctl/src/io.rs"
line = 1897
claim = "repo_or_cwd_root: the one cached per-process root resolution most verbs reach"

[[source]]
path = "tomlctl/src/lib.rs"
line = 92
claim = "lib wrappers (snapshot and others) take an explicit root and bypass repo_or_cwd_root"

[[source]]
path = "tomlctl/src/ledgers.rs"
line = 35
claim = "LedgerKind has only the three v1 ledger kinds"

[[source]]
path = "glimpse/src/writer.rs"
line = 14
claim = "glimpse imports LedgerRef/LedgerKind and calls ledger_transition/classify/restore (216-225)"

[[source]]
path = "tomlctl/Cargo.toml"
line = 100
claim = "lint config denies rustdoc link rot and two clippy lints only; nothing denies unused pub items"

[[source]]
path = "xtask/src/main.rs"
line = 25
claim = "xtask is the workspace's install task runner, dependency-free, with one task"

[[source]]
path = "Cargo.toml"
line = 7
claim = "workspace members are tomlctl, glimpse and xtask"

[[source]]
path = ".claude/gates.toml"
line = 35
claim = "the clippy gate's paths already cover xtask/**/*.rs and xtask/Cargo.toml"

[[source]]
path = "tomlctl/src/tasks/store.rs"
line = 52
claim = "is_v2_flow: a flow is v2 when its directory holds plan.toml"

[[source]]
path = "tomlctl/src/capabilities.rs"
line = 1
claim = "capabilities reflect the live clap tree; only FEATURES and SUBCOMMANDS are hand-kept"

[[source]]
path = "tomlctl/src/cli/types/mod.rs"
line = 40
claim = "FEATURES: the one hand-kept capability list"
```

## What the change does to the code as it stands

Most of the work is deletion (W1, W4, W7) and text renaming (W6 in `claude/`). The present module boundaries absorb those: a cut verb is removed from its own `<group>/` module, `cli/types/<group>.rs` and `<group>/dispatch.rs`, and `capabilities` reflects the clap tree (`capabilities.rs:1-5`). Three parts of the future state would each force an edit on the code as it is now. Those three edits are what this note restructures.

### 1. The migration cannot live in `tomlctl/` or `scripts/`

The migration has to name the old layout. It rewrites `[[runs]].command` from the values in `review/fields.rs:343` (`review-v2`, `optimise-v2`, `review-plan-v2`), rewrites `[[finding_links]].store` paths ending in `review-v2.toml`, moves `.claude/review-v2/` and the `.review-v2-runs`/`.implement-v2-runs` dirs, and finds v1 data by its directory names. The future state's `rg` sweep forbids any `-v2` name under `tomlctl/` and `scripts/`. It also says the user runs the migration "at a quiet moment of their choosing", so the migration must stay available next to the new binary indefinitely. A `tomlctl migrate` verb would therefore break the sweep permanently, and would be the very "reader of the old names" the future state rules out.

- **Draft:** `cargo xtask migrate <folder> [--apply]`. It goes in `xtask/src/migrate/`, split by responsibility so each task touches about three files:
  - `discover.rs` finds the git repos under the folder that hold `.claude/flows` or an old store dir.
  - `classify.rs` sorts each repo's flows into v1 (no `plan.toml`, the rule at `tasks/store.rs:52`) and v2, and finds blockers. A blocker is an open `[[run]]` in `plan.toml`, or a dirty flow store reported by `git status --porcelain`.
  - `rewrite.rs` holds the old→new name map and does the TOML-level transform. It renames `checkpoints`→`milestones`, drops `policy`, `plan_path`, `last_import_refs` and the markdown row fields, rewrites the command values and store paths, and moves the files.
  - `report.rs` prints what each repo would discard, rename or block on.
  - `main.rs` gains one arm (`main.rs:31-44`).
- **Why xtask:** it is already the workspace member that builds and installs the binary (`main.rs:1-15`), so the migration is built from the same commit as the binary it prepares stores for. It sits outside every swept directory, and its clippy and fmt gates already exist (`gates.toml:35`, `.githooks/pre-commit:87`).
- **Tie to the new schema:** xtask takes `tomlctl` as a path dependency. tomlctl exposes a small set of pub wrappers in `lib.rs` that name no old layout. One takes a transformed `toml::Value`, parses it with the new schema, writes it canonically with its sidecar, and re-reads it with integrity verified. Another reports the open runs of `plan.toml`. That makes "opens under the new names with `--verify-integrity`" a check made by the same code the new binary runs, whichever `tomlctl` is on PATH when the user migrates. Old names stay in xtask; the schema stays in tomlctl.
- **Cost:** xtask has no dependencies today (`xtask/Cargo.toml`), so `cargo xtask install` would first compile the tomlctl lib in the dev profile.
- **Refuted if:** the planner accepts a sweep exclusion for one tomlctl module. Then a `tomlctl` verb is equivalent, and the only cost left is the old names staying in the binary.

### 2. The refusal needs one repo-level seam, not old-name detection or per-store versions alone

The new binary has to refuse an unmigrated repo with one error naming the migration call.

- **It cannot detect old names:** that puts `-v2` literals back into `tomlctl/`.
- **Store version floors alone do not refuse:**
  - `review/store.rs:1613-1617` seeds a missing store on write. In an unmigrated repo, `review run start --slug x` would quietly create `review.toml` next to the old `review-v2.toml`, and flow-less scope stores would do the same under the new scope dir. Neither path ever reads a tasks store.
  - The ladders give a migrated store no distinguishing version. `tasks/schema.rs:1008-1022` stamps the lowest of versions 1 to 7 that the keys need, and `review/store.rs:512-517` stamps 1 or 2. `from_toml` refuses only newer versions (`tasks/schema.rs:865`), never older ones.
- **Draft:** a new `tomlctl/src/layout.rs`.
  - It holds every name: per-flow and scope review store, scope dir, review and implement run dirs, the `[[runs]].command` vocabulary, the lens skill dir, and the tracked-path list.
  - It holds `require_migrated(root)`, which keys on a repo-level layout stamp under `.claude/`. The migration writes the stamp, and the first store creation in a repo that has no flow data writes it too.
  - `repo_or_cwd_root` (`io.rs:1897`) calls the check once and caches it beside the root. The lib wrappers that take an explicit root (`lib.rs:92` and its siblings, which glimpse calls) call it as well.
  - Each store's ladder collapses to one version that is always written and required on read. Below it, the error names `cargo xtask migrate`. This removes the V2–V6 constants, `holds_v*_keys`, and `holds_v2_rows`.
- **Refuted if:** every review write path is shown to read the flow's `tasks.toml` first, or `no_create` becomes the default. A tasks-store version floor would then catch every unmigrated repo, and the stamp would not be needed.

### 3. Pull the names into `layout.rs` before the rename, so the breaking milestone flips one module

At HEAD the review store name, the scope dir and the run dirs are spelled out at many production sites:

- `review/store.rs:53-59`
- `plan/store.rs:33`
- `plan/lane.rs:44`
- `plan/emit.rs:554-557`
- `review/stats.rs:274,280`
- `store_guard.rs:145,165`
- `flow/tracking.rs:32,45-48`
- `plan/claims.rs:124`
- `review/fields.rs:343`
- `review/catalogue.rs:2261`
- `agents/correlate.rs:268`
- help strings in `cli/types/review.rs`, `review/stats.rs`, `review/digest.rs`, `review/runs.rs` and `cli/types/plan.rs`

The rename has to land together with skills, commands, Workflows and glimpse, in the milestone the engine runs from a fresh session. Done as it stands, that one breaking commit edits about 15 tomlctl files.

- **Draft:** an earlier, non-breaking milestone adds `layout.rs` with the current values. It points those sites at it, and points the tests that only need "the store path" at the constants. It changes no behaviour, so the installed binary keeps every other repo running.
- **The rename milestone then:** flips the values in `layout.rs`, adds the version floor and refusal, renames the TOML key in `tasks/schema.rs` `from_toml`/`to_toml` (the Rust `Checkpoint` identifiers can stay; the on-disk key is the only breaking part), and edits the remaining test literals.
- **The JS↔Rust ledger-line contract** stays a cross-file edit that `layout.rs` cannot absorb: `review-v2.js:105,140`, `plan-v2-review.js:76-77` and `harness.test.mjs:257` against `correlate.rs:268`. One task should own all four.
- **glimpse:** it reads these names through the lib, so `layout.rs` also exports the review-store and run-dir names as pub consts. Its own literals today are only test fixtures (`source/doc.rs:401-407`, `view/doc_view.rs:344,360`).
- **Refuted if:** the production sites listed above already route through one constant at HEAD. They do not: `stats.rs` and `store_guard.rs` use inline literals.

### Sequencing the structure allows (not a restructure)

The ordering constraint says tomlctl's ledger facade and glimpse's ledger views "change together", but nothing forces that. Every facade entry point is a `pub fn` in `lib.rs`, and `tomlctl/Cargo.toml:100-111` denies nothing that would flag an unused pub item. glimpse can therefore drop its `LedgerKind`/`ledger_*` uses first: `writer.rs:14,216-225`, `source.rs`, `source/scan.rs`, `source/mode.rs`, `app.rs`, `runtime.rs`, `watch.rs`, `actions.rs`, `ledger.rs`, `view/selector.rs`. The `ledgers.rs` facade (`LedgerKind` is only the three v1 kinds, `ledgers.rs:35-42`) and its `lib.rs` wrappers can then be deleted in a separate, file-disjoint task.

- **Refuted if:** `cargo clippy --workspace` with the repo's flags warns on an unused pub lib fn.

## Coverage

- **Read in full:** `docs/ideas/consolidation/README.md`, `plan-input.md`, `tomlctl/src/integrity.rs`.
- **Read in part:** `store_guard.rs` (1-200), `lib.rs` (1-220), `review/store.rs` (header, 505-520, 670-700, 1280-1330, 1600-1625), `tasks/schema.rs` (outline, 853-880, 1000-1060), `tasks/store.rs` (40-75), `io.rs` (1897-1925), `capabilities.rs` (1-120), `xtask/src/main.rs` (1-120), `glimpse/src/source/doc.rs` (395-410).
- **Swept with `rg`:** every `-v2`, run-dir, `checkpoints` and `tomlctl::` site under `tomlctl/src`, `glimpse/src` and `claude/workflows`.

Alternatives ruled out:

- **The migration as a `tomlctl` verb:** breaks the sweep and stays a permanent old-name reader (§1).
- **The migration as a `scripts/` shell script:** breaks the sweep, and would re-implement the sidecar format and schema validation outside tomlctl.
- **A new workspace crate for the migration:** works, but adds a member, new gate paths and a new install target that xtask already provides.
- **Splitting `tasks/schema.rs` (3333 lines) before the rename:** the rename's edits there (key rename, policy strip, version floor) all sit in one `from_toml`/`to_toml` pair (853-1180). They form one coherent change for one task, so splitting buys no parallel width.
- **Splitting `FEATURES` per verb group:** it is the only hand-kept capability list (`cli/types/mod.rs:40`). One task per prune milestone can own it.
- **Restructuring `claude/`:** the rename there is per-file text, and file-disjoint by nature.
- **A per-store version floor as the only refusal:** ruled out in §2.
