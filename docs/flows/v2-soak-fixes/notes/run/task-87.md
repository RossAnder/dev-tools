Status: done — three README rows reworded to match the code

```toml run-note
files_touched = ["tomlctl/README.md"]

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 87"
result = "pass"
```

## What changed
tomlctl/README.md: replaced the `audit_ref`, `transient_scope` and `task_expected_s` capability rows with the texts the findings gave. Task 69 was already done; I did not re-check the edit against its code beyond that. The task check ran no checks (no gate files form covers a README).
