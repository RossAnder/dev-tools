Status: done — cargo xtask migrate-transcripts reports, then with --apply rewrites, absolute agents.toml transcript paths to the relative form

```toml run-note
files_touched = ["xtask/src/main.rs", "xtask/src/migrate_transcripts.rs", "xtask/src/migrate/mod.rs", "xtask/src/migrate/apply.rs", "tomlctl/src/migrate_support.rs", "xtask/tests/migrate_transcripts.rs", "xtask/tests/fixtures/transcripts/agents.toml"]

[[deviations]]
what = "xtask/src/migrate/discover.rs is not edited: discover::repos was already pub(crate), so only its module declaration in migrate/mod.rs became pub(crate) mod discover (apply likewise)"
why = "the function's visibility was not what kept it private; the private mod line was"
means = "detail: make discover::repos reachable as pub(crate)"

[[deviations]]
what = "a Claude Code row is relativised only when the directory after projects/<x>/ equals the row's session_id (any directory when the row has none), and the last projects/ in the path wins"
why = "keeps a repo path that itself contains a projects/ directory from being cut in the wrong place, and leaves a row whose path names some other session alone instead of storing a key the resolver would scan for wrongly"
means = "detail: keep from <session_id>/ on when the path has the shape .../projects/<x>/<session_id>/..."

[[deviations]]
what = "backups go under .git/migrate-backup/<UTC stamp>-transcripts, and only for repositories with rows to rewrite, holding each rewritten store and its sidecar"
why = "a distinct suffix keeps a migrate-transcripts run from colliding with a cargo xtask migrate backup made in the same second; a second --apply with nothing to do then makes no backup at all"
means = "detail: back up under .git/migrate-backup/<stamp>"

[[deviations]]
what = "write_agents_store returns Result<bool> (whether it wrote), refuses a store whose sidecar disagrees with it, parses the rewritten document with the agents schema before writing, writes the document as edited rather than re-canonicalised, and never creates a missing store; agents_store_path(root, slug) is added beside it"
why = "follows the existing prune_array and abandon_runs idioms in migrate_support, and keeps the rewrite a minimal diff of the store hooks write"
means = "detail: write_agents_store(root, slug, rewrite) signature"

[[checks]]
command = "tomlctl plan task-check --slug trustworthy-flow-runs --task 19"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- migrate_support::tests"
result = "pass"

[[checks]]
command = "target/debug/xtask migrate-transcripts ."
result = "pass"
```

## What changed

- `tomlctl/src/migrate_support.rs`: new `agents_store_path` and `write_agents_store(root, slug, rewrite)`. It takes the store's exclusive lock, verifies an existing sidecar, reads the store inside the lock, applies `rewrite`, and only when it returns true checks the result with the agents schema, writes it with its sidecar and re-verifies. Two unit tests cover rewrite/no-op/missing-store and the schema-break and sidecar-mismatch refusals.
- `xtask/src/migrate/mod.rs`: `apply` and `discover` are `pub(crate) mod`.
- `xtask/src/migrate/apply.rs`: `back_up` now builds its path list and calls the new `pub(crate) back_up_paths(root, stamp, rels)`, which holds the old copy loop unchanged, so `cargo xtask migrate` behaves as before (its tests pass in the task check).
- `xtask/src/migrate_transcripts.rs` (new): argument parsing, discovery through `discover::repos` (a folder that is itself a work tree is one repo), a per-repo dry-run report listing each row `id: old -> new`, and `--apply`, which backs up and writes each changed store through `write_agents_store`, recomputing the rewrite inside the lock. The pure `relativise` keeps from `<session_id>/` on for non-Codex rows under `projects/<x>/`, and from `sessions/` on for Codex rows under `sessions/YYYY/MM/DD/`. It leaves relative, empty and unknown-shape values alone, so a second run changes nothing. An unreadable store is reported and makes the command exit non-zero. No layout version change.
- `xtask/src/main.rs`: registers `migrate-transcripts` and adds its usage line.
- `xtask/tests/migrate_transcripts.rs` and `xtask/tests/fixtures/transcripts/agents.toml` (new): the fixture holds one row of each shape: Claude absolute, Codex absolute, already relative, and another absolute path. The tests check that a dry run reports exactly the two rewritable rows and changes no file. They also check that `--apply` over the work tree itself rewrites those two, leaves the others alone, writes a verifying sidecar and a backup holding the old store, and that a second `--apply` changes nothing and makes no second backup.

The first task-check calls reported `noise`: sibling edits in `tomlctl/src/plan/gate/record.rs`, `verdict.rs` and `emit.rs` were in flight and the crate did not compile. The last call ran all 11 checks and passed. A dry run over this repository reports 2224 rows it would rewrite and writes nothing. This task did not run the `--apply`, which milestone B does.
