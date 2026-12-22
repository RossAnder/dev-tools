Status: done — the two failing-migration tests build their repository through one helper

```toml run-note
files_touched = ["xtask/src/migrate/apply.rs"]

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 74"
result = "pass"
```

## What changed

`xtask/src/migrate/apply.rs`, test module only: added `refused_second_store(with_flow)`, which builds the local-mode repository with a good `a.toml`, a refused `b.toml` and, when asked, a flow. `a_run_failing_on_a_second_scope_store_can_be_repaired_and_rerun` and `deleting_the_created_files_and_copying_the_backup_back_restores_the_tree` both call it. The first now also gets `tasks.toml` and the old review store in its flow. The second reads the exclude file from the seeded repository before the run and compares against that after restoring. No assertion was dropped.
