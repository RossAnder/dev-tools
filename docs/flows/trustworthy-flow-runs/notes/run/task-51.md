Status: done — moved `python -m pytest -k 'a and not b'` to the narrowed list of the audit test

```toml run-note
files_touched = ["tomlctl/src/agents/audit.rs"]

[[checks]]
command = "tomlctl plan task-check --slug trustworthy-flow-runs --task 51"
result = "pass"
```

## What changed
`tomlctl/src/agents/audit.rs`: in the unit test, the `-k 'a and not b'` command moved from the not-narrowed list to the narrowed list; `pytest -k 'not slow'` stays in the other list. No code change.
