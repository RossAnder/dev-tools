Status: done — migrate lists the rewritten exclude block for a local-mode clone

```toml run-note
files_touched = ["xtask/src/migrate/apply.rs"]

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 31"
result = "pass"
```

## What changed

`xtask/src/migrate/apply.rs`: in `migrate()` the exclude-block step now runs just after `discard::apply`, before any step that creates a store; its condition, error text and done line are unchanged. Added the test `migrating_reports_the_rewritten_local_exclude_block`, and imported the two block markers into the test module.
