Status: done — removed the two tests that repeat cases of an_unknown_task_is_not_found_from_every_verb

```toml run-note
files_touched = ["tomlctl/tests/tasks_write.rs", "tomlctl/tests/tasks_read.rs"]

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 121"
result = "pass"
```

## What changed

- `tomlctl/tests/tasks_write.rs`: deleted `update_refuses_an_id_the_store_does_not_carry` and its doc comment.
- `tomlctl/tests/tasks_read.rs`: deleted `a_fetch_for_an_absent_row_is_a_not_found_envelope` and its doc comment.

`an_unknown_task_is_not_found_from_every_verb` runs the same `update` and `show` calls and checks the kind, the message and the unchanged store.
