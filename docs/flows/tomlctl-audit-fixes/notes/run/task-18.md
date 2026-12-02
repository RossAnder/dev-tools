Status: done — propose test now runs from the sandbox root and is split into portable and unix halves

```toml run-note
files_touched = ["tomlctl/tests/review_cells.rs"]

[[checks]]
command = "grep -q 'current_dir(&repo.root)' tomlctl/tests/review_cells.rs"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check < tomlctl/tests/review_cells.rs"
result = "pass"
```

## What changed
`tomlctl/tests/review_cells.rs`: added `seeded_repo` and `propose_cmd` helpers (the command sets `current_dir(&repo.root)`). The test is split into `propose_out_lands_in_the_runs_root` (no cfg) and `propose_out_refuses_one_linked_outside` (`#[cfg(unix)]`). The second no longer removes `.review-v2-runs`, since the first half no longer creates it. No compile or test run was done: the tests build the shared crate, which the gate runs.
