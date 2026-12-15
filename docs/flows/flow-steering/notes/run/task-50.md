Status: done — marker_text comment and module header corrected in evidence.rs

```toml run-note
files_touched = ["tomlctl/src/backlog/evidence.rs"]

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 50"
result = "pass"
```

## What changed
`tomlctl/src/backlog/evidence.rs`: the `marker_text` doc comment now says the caption keeps the summary the item had at creation and `backlog edit` may correct the stored one later. The module header now says a row's `evidence` holds refs and never a path, count or listing of the directory, and the paragraph is rewrapped.

The task check reported two `noise` outcomes (lint and narrow). Both fail to compile on `ids::position_to_fold` in `tomlctl/src/backlog/add.rs`, a sibling's in-flight edit. I left them alone.
