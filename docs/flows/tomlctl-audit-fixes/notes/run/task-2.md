Status: done — git status and check-ignore reads moved into tomlctl/src/plan/worktree.rs, behaviour unchanged

```toml run-note
files_touched = ["tomlctl/src/plan/worktree.rs", "tomlctl/src/plan/drift.rs", "tomlctl/src/plan/commit_paths.rs", "tomlctl/src/plan/mod.rs"]

[[deviations]]
what = "lane.rs left unedited: it keeps calling drift::uncommitted_files"
why = "uncommitted_files stays in drift.rs as the thin wrapper the detail asks for, so lane.rs's import still resolves and its behaviour is unchanged; switching it to worktree::uncommitted would duplicate the flow-directory skip list that a later lane task replaces anyway"
means = "switch every caller's imports"

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml --all-targets"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check on worktree.rs, drift.rs, commit_paths.rs; stdin check on mod.rs"
result = "pass"

[[checks]]
command = "grep -q 'fn ignore_rules' tomlctl/src/plan/worktree.rs && grep -q 'fn git_status' tomlctl/src/plan/worktree.rs"
result = "pass"

[[checks]]
command = "! grep -q 'fn ignore_rules' tomlctl/src/plan/commit_paths.rs"
result = "pass"
```

## What changed

- `tomlctl/src/plan/worktree.rs` (new): `uncommitted(root, skip)`, `git_status`, `status_entries`, `parse_status`, `ignore_rules` (now `pub(super)`) and `parse_check_ignore`, moved verbatim, with their two unit tests (`status_entries_drop_their_codes_and_the_flow_directories`, `check_ignore_records_drop_negated_rules`).
- `tomlctl/src/plan/drift.rs`: `uncommitted_files` is now a thin call to `worktree::uncommitted` with both flow directories as the skip; the moved functions and their test are gone.
- `tomlctl/src/plan/commit_paths.rs`: imports `git_status`, `ignore_rules`, `status_entries` from `worktree`; its own `ignore_rules`, `parse_check_ignore`, test module and the now-unused `std::io::Write`, `Path`, `Command`, `Stdio` imports are removed. No matching logic touched.
- `tomlctl/src/plan/mod.rs`: `mod worktree;` declared.

The gate-run accept check (plan drift, commit-paths and lane-check integration tests) was left to the gate as its `Run by:` line says. The clippy run passed before the final trailing-blank-line removal in commit_paths.rs, which rustfmt then confirmed.
