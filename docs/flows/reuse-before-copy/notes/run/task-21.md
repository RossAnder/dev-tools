Status: done — a worker's siblings line now names only files another worker can hold while it runs

```toml run-note
files_touched = ["claude/workflows/implement-milestone.js", "claude/workflows/tests/harness.test.mjs"]

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 21"
result = "pass"
```

## What changed

- `claude/workflows/implement-milestone.js`: the siblings list is built by `siblingFiles`. It leaves out pending tasks that wait on the starting task through `needs` or `after`, directly or through others, and those its `conflicts` names. It drops the task's own files, compared by `fileKey`, with a folder entry covering the paths beneath it. Tasks the starting one waits on need no filter, since they are done before it starts. `SCRIPT_VERSION` is now 11.
- `claude/workflows/tests/harness.test.mjs`: three `siblings: ` tests beside the pool's `conflicts: ` tests.
