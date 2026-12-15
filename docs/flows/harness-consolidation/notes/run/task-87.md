Status: done — landed status line added; final sweep checks pass

```toml run-note
files_touched = ["docs/ideas/consolidation/README.md"]

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 87"
result = "pass"
```

## What changed
Added a status line under the title of docs/ideas/consolidation/README.md naming the harness-consolidation flow and leaving W8 to glimpse's own plan. The task check ran all five checks with no failures and no sweep hits.
