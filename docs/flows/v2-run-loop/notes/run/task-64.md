Status: done — gate base remove now refuses an unregistered path holding tracked files of the main tree

```toml run-note
files_touched = ["tomlctl/src/gate/base.rs", "tomlctl/tests/gate_base.rs"]

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check on both files"
result = "pass"
```

## What changed

- `tomlctl/src/gate/base.rs`: `refuse_main_tree` now calls a new `holds_tracked_content`. It refuses an `at` inside the main tree that is not in `git worktree list --porcelain` and that `git ls-files` reports tracked files under. This runs before `unlink_all`.
- `tomlctl/tests/gate_base.rs`: new test `remove_refuses_a_tracked_directory_of_the_main_tree` removes `--at src` and checks it is refused and `src/lib.rs` is still there. The test was not run, since the gate runs tests.
