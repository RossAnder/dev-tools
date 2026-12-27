Status: done — the doc of `RunNote.reason` now says entries are dropped, not only checks

```toml run-note
files_touched = ["tomlctl/src/plan/run_note.rs"]

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 45"
result = "pass"
```

## What changed

`tomlctl/src/plan/run_note.rs`: in the doc comment of `RunNote.reason`, `which checks a present block dropped` became `which entries a present block dropped`. No behaviour changed.
