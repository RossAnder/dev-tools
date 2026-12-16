Status: done — migrate_support writes now lock under the target repo's own lock dir

```toml run-note
files_touched = ["tomlctl/src/io.rs", "tomlctl/src/migrate_support.rs"]

[[checks]]
command = "tomlctl plan task-check --slug trustworthy-flow-runs --task 33"
result = "pass"
```

## What changed
- `tomlctl/src/io.rs`: added `lock_path_in(root, target)` (root canonicalised), `with_exclusive_lock_in(root, path, f)` and an inner `with_exclusive_lock_at`; `lock_path_for` and `with_exclusive_lock` keep their behaviour via the cwd root.
- `tomlctl/src/migrate_support.rs`: `write_agents_store`, `abandon_runs`, `prune_array` and `write_and_verify` use the rooted lock; the last two gained a `root` parameter.

The task check formatted one file; the edits were applied with a script rather than the Edit tool.
