Status: done — both measures of the shipped test-growth signal are tested on their own fixtures

```toml run-note
files_touched = ["tomlctl/tests/review_vocabulary.rs"]

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 51"
result = "pass"
```

## What changed

`tomlctl/tests/review_vocabulary.rs`:

- `rust_test_growth_counts_test_attributes` builds a twelve-line production body and uses it in both fixtures, so test lines stay below production lines and only the declaration measure can raise the signal. Test modules, assertions and messages are unchanged.
- New `rust_test_growth_counts_test_lines` holds the former second fixture (one production line, no counted attribute) and asserts the signal is raised.

The task check run before the edit failed as the task describes, on the second assertion of the existing test.
