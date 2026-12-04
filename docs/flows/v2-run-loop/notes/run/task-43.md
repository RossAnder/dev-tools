Status: done — wrote the before/after procedure counts per run path

```toml run-note
files_touched = ["docs/flows/v2-run-loop/design/context-counts.md"]

[[checks]]
command = "grep checks from the accept entry over docs/flows/v2-run-loop/design/context-counts.md"
result = "pass"
```

## What changed

Created `docs/flows/v2-run-loop/design/context-counts.md`. It has one table per run path (plan-v2, implement-v2, apply-v2, review-v2) with before counts from `git show 2c3bef58:<path> | wc -c` and after counts from `wc -c` at the working tree, per-path totals, the branch-only files, and the command used. Every path shrank in total (plan-v2 15,876 down without the cold read, implement-v2 22,554, apply-v2 18,312, review-v2 9,600). Several individual files grew, and the file says which. The before figures differ slightly from the context-budget note's, which were taken from the working tree.
