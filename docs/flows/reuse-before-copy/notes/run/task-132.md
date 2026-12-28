Status: done — review.md states once which error an unknown run id gives

```toml run-note
files_touched = ["claude/skills/tomlctl/references/review.md"]

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 132"
result = "pass"
```

## What changed

`claude/skills/tomlctl/references/review.md`: under Shared behaviour, the Output bullet now says a run id the store does not hold is `kind=not_found`, with `file` set to the store, from every verb that takes one, except `list --run`. The same words were removed from the `--run` row of `review digest` and from the `review recheck-targets` paragraph, which the finding allows.

The gate runs the `reproduce-status` accept check.
