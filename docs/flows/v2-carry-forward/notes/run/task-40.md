Status: done — the two comments now say when `own` is absent and what a missing figure does to the output

```toml run-note
files_touched = ["tomlctl/src/plan/duplicates.rs"]

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 40"
result = "pass"
```

## What changed

`tomlctl/src/plan/duplicates.rs`, comments only:

- Module header: the sentence about the size alone having no line now says that a missing size has no line, and that a missing `own` count is left out of both the lines and the digest.
- Doc comment of `Figures::own`: now also names the case of a check that found no duplicate, matching `DuplicateCheck::own_shipped`.
