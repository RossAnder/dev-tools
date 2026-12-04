Status: done — added two plan next tests covering launch with in-progress rows and the settle list's unstamped and request entries

```toml run-note
files_touched = ["tomlctl/tests/plan_next.rs"]

[[checks]]
command = "rustfmt --edition 2024 --check tomlctl/tests/plan_next.rs"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^plan_next::/)'"
result = "pass"
```

## What changed

`tomlctl/tests/plan_next.rs` gained two tests.

- `an_in_progress_row_with_no_open_run_gives_launch` pins step `launch` and an empty `settle`, first with no run and then with a finished `implement:A` run.
- `settle_lists_unstamped_and_request_entries_but_not_a_milestone_scoped_run` checks that `settle` is `[unstamped B, request Q1]` in that order, with no entry for the open `elaborate:B` run.

Fixture note: the spec said "A picked, B unstamped". An unstamped milestone empties the schedule's pick, and `plan next` then falls back to the first unstamped milestone, which is never listed in `settle`. So both A and B hold a done, unstamped row; A is the milestone `plan next` reports and B is listed. The test asserts `milestone == A`.
