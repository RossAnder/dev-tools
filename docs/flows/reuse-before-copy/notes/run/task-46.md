Status: done — added a siblings test that asserts the second started task is told the running task's files

```toml run-note
files_touched = ["claude/workflows/tests/harness.test.mjs"]

[[reuse]]
need = "collect the siblings line of each dispatched worker"
found = "claude/workflows/tests/harness.test.mjs siblingsOf"
did = "called"

[[checks]]
command = "node --test --test-name-pattern='siblings:' claude/workflows/tests/harness.test.mjs"
result = "pass"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 46"
result = "pass"
```

## What changed

`claude/workflows/tests/harness.test.mjs`: one test, `siblings: a task started beside a running one is told its files`, placed after the own-files siblings test. Two tasks with disjoint files start in the same pool pass, so the second one's `siblings:` line comes only from the running task.

The task check does not run this test file, so the four `siblings:` tests were run by hand.
