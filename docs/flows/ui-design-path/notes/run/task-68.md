Status: done — ui-judge refuses a run directory or pair with an empty segment

```toml run-note
files_touched = ["claude/workflows/ui-judge.js", "claude/workflows/tests/ui-judge.test.mjs"]

[[reuse]]
need = "refusing a path with an empty segment"
found = "claude/workflows/ui-judge.js isPlainPath"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 68"
result = "pass"
```

## What changed

- `claude/workflows/ui-judge.js`: `isPlainPath` refuses an empty segment as well as `.` and `..`; one leading slash still passes, and trailing slashes are trimmed as before. The `run_dir` message names the empty segment. The separate empty-`run_dir` condition is gone, since `isPlainPath` now refuses an empty path and `/`.
- `claude/workflows/tests/ui-judge.test.mjs`: a run directory and a pair with a doubled slash are among the args that launch nothing.
