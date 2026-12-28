Status: done — added the two blank-value cases to the visual script's bad-args table

```toml run-note
files_touched = ["claude/workflows/tests/visual.test.mjs"]

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 214"
result = "pass"

[[checks]]
command = "node --test --test-name-pattern='bad args refuse' claude/workflows/tests/visual.test.mjs"
result = "pass"
```

## What changed

`claude/workflows/tests/visual.test.mjs`: the bad-args table now holds a case for a `design` of spaces and one for a look `task` of spaces, placed after the `design: undefined` case.
