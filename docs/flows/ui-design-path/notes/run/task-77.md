Status: done — the two look-answer step tests are one test looping over both answers

```toml run-note
files_touched = ["tomlctl/tests/plan_next.rs"]

[[reuse]]
need = "a step test run once per look answer"
found = "tomlctl/tests/plan_next.rs surface_keep_old_leads_from_the_next_passed_gate_to_the_commit"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 77"
result = "pass"
```

## What changed

`tomlctl/tests/plan_next.rs`: the other-version test is deleted. The keep-old test now runs its body for both `keep-old` and `other-version` and is named `surface_keep_old_or_other_version_leads_from_the_next_passed_gate_to_the_commit`.

The file's `assert_step` helper takes no context message, so the answer is named on failure by an `eprintln!` at the top of each loop pass, and the helper's many other callers stay as they are.
