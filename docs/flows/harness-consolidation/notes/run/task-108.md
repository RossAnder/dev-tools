Status: done — tasks.toml is now seeded at tasks::schema::SCHEMA_VERSION

```toml run-note
files_touched = ["tomlctl/src/io.rs"]

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 108"
result = "pass"

[[tangential]]
kind = "annoyance"
area = "tomlctl/src/io.rs"
summary = "warn_if_created still prints (schema_version=1) for every seeded file, including tasks.toml"
why = "message is now inaccurate for tasks.toml"
```

## What changed

`seed_doc_for` in `tomlctl/src/io.rs` overrides `schema_version` with `crate::tasks::schema::SCHEMA_VERSION` when the basename is `tasks.toml`. The test `seed_doc_for_recognised_files_all_seed_skeleton` expects that version for tasks.toml and 1 for the rest.
