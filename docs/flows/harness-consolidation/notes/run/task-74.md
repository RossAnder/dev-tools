Status: done — cargo xtask migrate <folder> --apply backs up, discards, renames, rewrites, verifies and stamps each unblocked repo, and leaves blocked or stamped repos untouched

```toml run-note
files_touched = ["xtask/src/migrate/apply.rs", "xtask/src/migrate/rewrite.rs", "xtask/src/migrate/discard.rs", "xtask/src/migrate/mod.rs", "xtask/src/migrate/report.rs", "tomlctl/src/migrate_support.rs", "tomlctl/src/flow/tracking.rs"]

[[deviations]]
what = "Four new tomlctl::migrate_support entry points (prune_registry, remove_input_records, remove_settings_keys, rewrite_exclude_block), and exclude_path, write_block and BLOCK_START in flow/tracking.rs made pub(crate); granted by request Q18"
why = "The constraint routes every store write through migrate_support, which had no writer for the registry, the inputs store, settings.json or the exclude block. The exclude block is written by tracking's own write_block so its patterns and markers are not copied. BLOCK_START was made visible as well as the two functions the request named, so the rewrite touches only a file that already holds a block (a tracked-mode repo has none)"
means = ""

[[deviations]]
what = "The backup goes to <repo>/.git/migrate-backup/<UTC YYYYMMDDTHHMMSSZ>/ and copies more than the detail lists: besides .claude/flows/, the registry, backlog and inputs stores and their sidecars, it copies .claude/review-v2/, .claude/settings.json, .git/info/exclude and every discarded path outside .claude/flows/ (v1 ledgers, plan documents)"
why = "Inside the git directory it is never committed or swept, and in a local-mode repo where flow data is untracked it is the only copy of everything the migration removes or rewrites. Alternatives: a dir under .claude/ (could be committed in tracked mode) or outside the repo (no obvious place across eight repos)"
means = ""

[[deviations]]
what = "Under --apply the report is printed first as the plan, then an 'applied:' section per repo (migrated with its backup and the lines of what was done, blocked, already migrated, or FAILED with its backup); the command exits non-zero when any repo failed part way. report.rs's header and closing hint change under --apply"
why = "The report already lists each blocker, so the apply summary only points back to it; a failed repo carries no stamp, so tomlctl keeps refusing it until it is restored or finished"
means = ""

[[deviations]]
what = "Merging [[checkpoints]] keeps checkpoint order as the milestone order, takes the checkpoint's rationale unless the milestone holds a non-blank one, creates a milestone row for a checkpoint with none, and appends milestones no checkpoint names after them"
why = "A v7 [[milestones]] row held only execution facts keyed by a checkpoint id, and the checkpoint held the rationale and the authored order; milestone order breaks scheduling ties"
means = ""

[[tangential]]
kind = "bug"
area = "xtask/src/migrate/classify.rs"
summary = "The plan-directory settings detection matches the literal text \"tomlctl.plansDirectories\", but tomlctl wrote that setting nested, as {\"tomlctl\": {\"plansDirectories\": [...]}}, so the nested form is never reported or removed"
why = "A repo carrying only the nested key keeps it after migration; remove_settings_keys already removes the nested form when given the dotted path, so classify only needs to detect it, for example by checking for \"plansDirectories\""

[[tangential]]
kind = "debt"
area = "xtask/src/migrate/classify.rs"
summary = "clippy reports a collapsible if at the discard loop in classify()"
why = "One warning in the xtask crate; harmless, but it will show in every workspace clippy"

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 74"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- migrate_support"
result = "pass"

[[checks]]
command = "cargo clippy --manifest-path xtask/Cargo.toml --all-targets"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check < tomlctl/src/migrate_support.rs (and flow/tracking.rs, xtask/src/migrate/report.rs)"
result = "pass"
```

## What changed

- `xtask/src/migrate/rewrite.rs` (new): pure, idempotent transforms of raw TOML tables. `tasks_store` writes version 8: it drops the stripped root keys, merges `[[checkpoints]]` into `[[milestones]]`, renames the row key `checkpoint` to `milestone`, drops the stripped row fields, rewrites `[[changes]]` rows whose field is `checkpoint` to `milestone`, and points `[[finding_links]].store` at the renamed review store. `review_store` writes version 3: it renames each old `[[runs]].command` and drops the export fields from findings. `review_store_path` maps an old store path (flow or scope, `\` or `/`) to its current one. Unit tests cover each rule and the fact that a second pass changes nothing.
- `xtask/src/migrate/discard.rs` (new): carries out the classified discard set. It deletes files and directories, refusing any path that is not plain-relative and skipping anything already gone, and prunes registry entries, settings keys and input records through migrate_support.
- `xtask/src/migrate/apply.rs` (new): per repo. A stamped repo is left alone, and a blocked one (by `blocked(abandon)`) gets no backup and no write. Otherwise: back up, abandon open runs under `--abandon-open-runs`, discard, write each flow's review store under its new name and remove the old one with its sidecar, rewrite each tasks store, move the scope stores into `.claude/review/`, rename or merge the run dirs, rewrite the exclude block when the repo has one, verify every store (plan, tasks and review stores through the schema, others against their sidecars), and write the stamp last. Every store write goes through `migrate_support::write_*_store`. It also holds the summary lines and tests over temp git repos: a full migration, a second run that changes nothing, a blocked repo left untouched, abandoning an open run, and a refused store that fails the repo with no stamp.
- `xtask/src/migrate/mod.rs`: the new modules, `TASKS_VERSION = 8` and `REVIEW_VERSION = 3` (decision D35), and `run`, which now applies after printing the report instead of refusing `--apply`.
- `xtask/src/migrate/report.rs` (granted): the header and the closing hint depend on `--apply`.
- `tomlctl/src/migrate_support.rs` (granted): `prune_registry`, `remove_input_records` (both run under the store lock, refuse a sidecar mismatch, rewrite the sidecar and re-verify), `remove_settings_keys` (dotted paths, also drops objects left empty, keeps key order), and `rewrite_exclude_block` (only where a local-mode block exists, through tracking's `write_block`). Each has a unit test.
- `tomlctl/src/flow/tracking.rs` (granted): `exclude_path`, `write_block` and `BLOCK_START` are now `pub(crate)`.

Request Q18: the three paths (`tomlctl/src/migrate_support.rs`, `tomlctl/src/flow/tracking.rs`, `xtask/src/migrate/report.rs`) were all granted.

Not checked here: the xtask unit tests (`cargo test --manifest-path xtask/Cargo.toml --bin xtask -- migrate::`) are the gate's accept check, so I did not run them. They compile under clippy `--all-targets`. I also did not run the migration over a copy of this repository's real stores, which would have needed a binary build. The first real `--apply` (handover H2, step 5) is the first time it meets real v2 stores.
