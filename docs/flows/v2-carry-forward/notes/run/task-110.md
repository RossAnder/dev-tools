Status: done — added the test for the hold of a cleanup verified only plausible; it has not been run, because a neighbouring test file does not compile

```toml run-note
files_touched = ["tomlctl/tests/review_schedule.rs"]

[[reuse]]
need = "seed a review store with findings and stored verdicts and read the held rows"
found = "tomlctl/tests/review_schedule.rs a_test_removal_is_held_wherever_its_paths_name_the_test"
did = "followed"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 110"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^review_schedule::a_cleanup_verified_only_plausible_is_held/)'"
result = "not-run"
```

## What changed

`tomlctl/tests/review_schedule.rs`: added `a_cleanup_verified_only_plausible_is_held`. F1 carries verifier `plausible` then checker `unsettled` and is asserted to be the only held row; F2 carries verifier `plausible` then audit `confirmed` and is asserted to be scheduled.

`tomlctl/src/review/select.rs` is listed for the task but needed no edit: the finding asks only for a test.

The new test did not run and has not been type-checked: the integration test binary `it` fails to compile in `tomlctl/tests/plan_checkpoint.rs` (line 780, unexpected end of macro invocation in a `json!` call), a file this task does not hold, with an uncommitted edit in the tree. The task check's lint does not build test targets. The gate has to run this test.
