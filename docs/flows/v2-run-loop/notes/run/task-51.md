Status: done — README sample capabilities list and quick-tour plan/gate lines updated

```toml run-note
files_touched = ["tomlctl/README.md"]
```

## What changed

tomlctl/README.md: added "gate" to the sample subcommands array; added `next` to the plan verb list; listed all emit leaves (lane-check, commit-notes, schedule); added `tomlctl gate run`, `gate reap` and `gate base add|remove` lines. Doc-only edit; no builds or checks run (the accept check is the gate's).
