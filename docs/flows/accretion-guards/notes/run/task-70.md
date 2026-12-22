Status: done — a failed run now names the files it created, and deleting them then copying the backup back restores the tree

```toml run-note
files_touched = ["xtask/src/migrate/apply.rs"]

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 70"
result = "pass"

[[checks]]
command = "cargo test -p xtask --locked migrate::"
result = "pass"
```

## What changed

`xtask/src/migrate/apply.rs`:

- `back_up` also copies the current review scope directory.
- `Outcome::Failed` carries `created`, filled by the new `created_files`: the regular files under `.claude/flows/` and the scope directory that the backup does not hold, sorted and repo-relative. A listing failure is appended to the error. A top directory that is a symbolic link is passed over, because `copy_tree` backs none of it up and every file in it would otherwise be listed.
- `summary` prints the rerun first, then the restore steps with the listed files.
- The module header's last sentence now says the repository is refused until a rerun finishes the migration.
- New test `deleting_the_created_files_and_copying_the_backup_back_restores_the_tree`.

`created_files` walks the tree itself: `walk_files` in `classify.rs` is private and ignores read errors, which this listing has to report.

Request Q4, one change to `detail`, was granted: the test's before and after comparison leaves out `.claude/.locks/`, where tomlctl's store writes leave a `.gitignore` and lock files. The listing rule is unchanged.

The `xtask` filtered test run selects no test in the crate's integration test binaries; the milestone gate runs those.
