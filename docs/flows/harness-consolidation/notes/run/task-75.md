Status: done — cargo xtask migrate is proved end to end over eight fixture repos, seven tests passing

```toml run-note
files_touched = [
    "xtask/tests/migrate.rs",
    "xtask/tests/fixtures/ready",
    "xtask/tests/fixtures/minimal",
    "xtask/tests/fixtures/open-run",
    "xtask/tests/fixtures/review-run",
    "xtask/tests/fixtures/integrity",
    "xtask/tests/fixtures/clash",
    "xtask/tests/fixtures/checkpoints",
    "xtask/tests/fixtures/stamp",
]

[[deviations]]
what = "Three blockers (unreadable store, dirty path, unreadable git status) are built from the `minimal` fixture by a mutation in the test, not by fixture directories of their own; `docs/plans/old.premerge.md` is also written by the test"
why = "A deliberately unparsable TOML file committed under tests/fixtures could trip any tree-wide TOML reader. A dirty path and a broken `.git` only exist after the commit. `*.premerge.md` is git-ignored in this repository, so a committed fixture copy would never reach a clone"
means = "fixture repos under xtask/tests/fixtures"

[[deviations]]
what = "The fixture copy folds CRLF to LF, and the committed sidecars are digests of the LF bytes"
why = "Patterns in .gitattributes that pin flow stores to LF are anchored at the root `.claude/`, so they do not cover fixtures under xtask/tests/fixtures. A CRLF checkout under core.autocrlf would otherwise fail every fixture sidecar. The backup is compared with the copy laid into the temp repo, and the repo-level stores with the fixture file itself"
means = ""

[[tangential]]
kind = "debt"
area = ".gitattributes"
summary = "xtask/tests/fixtures/** has no eol pin, so its stores and .sha256 sidecars are checked out CRLF on a core.autocrlf=true clone"
why = "The test folds CRLF to LF when it lays a fixture, so it passes either way. A `xtask/tests/fixtures/** text=auto eol=lf` line would keep the checked-out fixtures byte-identical to their sidecars"

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 75"
result = "pass"
```

## What changed

- `xtask/tests/migrate.rs` (new) runs the built `xtask` binary (`CARGO_BIN_EXE_xtask`). For each repo, the test lays a fixture into a temp folder, then commits it in a fresh git repository with `add --force`. The seven tests are:
  - `a_report_writes_nothing_and_tomlctl_refuses_the_repo_until_it_is_migrated`: before migration, `tomlctl::layout::require_migrated` refuses the repo with a message naming `cargo xtask migrate`. The report-only run names every discard, the kept `docs/plans/` files, each rename and merge, the checkpoint merge and the authored value it drops. The tree is unchanged, with no backup and still refused.
  - `apply_discards_v1_keeps_unnamed_plan_documents_and_renames_v2`: after --apply:
    - removed: the v1 flow; its plan document with the `.premerge.md` and `.revised.md` siblings; the v1 ledgers; the executor files.
    - kept: `docs/plans/Notes.md` and `docs/plans/archive/kept.md`.
    - renamed and rewritten: the flow review store and the scope store, with their `command` values renamed and the export fields dropped.
    - moved or merged: the run directories.
    - pruned: the registry, the inputs and settings.json.
    - The stamp is written and `require_migrated` passes.
  - `apply_merges_checkpoints_into_milestones_and_strips_the_old_schema`: the tasks store ends at schema 8. The milestones follow checkpoint order. A checkpoint's rationale fills a milestone only when the milestone has none of its own, and the milestone's gates are kept. Each row's `checkpoint` becomes `milestone`, and the `[[changes]]` field is renamed. The stripped root keys and row fields are gone, and the finding link names the renamed review store.
  - `the_report_names_a_timestamped_backup_of_the_pre_run_stores`: the `backup:` line names `.git/migrate-backup/<YYYYMMDDTHHMMSSZ>`. That directory holds every pre-run file under `.claude/flows/` byte for byte. It also holds the registry, backlog and inputs stores and their sidecars, which match the fixture bytes.
  - `a_second_apply_finds_the_repo_migrated_and_changes_nothing`: idempotence. The second run reports the repo as already migrated, the tree is unchanged and no second backup is made.
  - `each_blocker_leaves_its_repo_with_neither_backup_nor_rewrite`: one --apply over nine blocked repos. They cover an open plan run, an unfinished review run, an integrity failure, a rename clash, unmatched checkpoints, a foreign layout stamp, an unreadable store, a dirty path, and a `.git` that git cannot read (isolated with `GIT_CEILING_DIRECTORIES`). Each repo gets its blocker line and "blocked, nothing written". Its tree is byte-identical and it gets no backup directory.
  - `abandon_open_runs_clears_an_open_plan_run_and_nothing_else`: `--abandon-open-runs` closes the open run as `abandoned` with the migrate reason, then migrates and backs up the repo. The repo blocked by an unfinished review run stays blocked and untouched.
- `xtask/tests/fixtures/` (new) holds eight fixture repos:
  - `ready`: one v1 flow and one v2 flow with `[[checkpoints]]`, old review stores, v1 ledgers, the registry, backlog and inputs with sidecars, settings, and old run directories, one of them merging into an existing current one.
  - `minimal`
  - one repo each for `open-run`, `review-run`, `integrity`, `clash`, `checkpoints` and `stamp`.

The task check passed, with the format fix applied to `migrate.rs`. All 7 tests passed in its `cargo test --test migrate` run. Its `cargo clippy --workspace --locked` does not lint test targets, so the new test file was compiled by the test run but not linted.
