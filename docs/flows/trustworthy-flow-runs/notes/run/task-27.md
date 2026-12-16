Status: done — verification.md's .NET narrow rerun now uses --filter-method {ids_methods}

```toml run-note
files_touched = ["claude/agents/verification.md"]

[[checks]]
command = "tomlctl plan task-check --slug trustworthy-flow-runs --task 27"
result = "pass"
```

## What changed

`claude/agents/verification.md`: the example rerun (:37), the MTP prose (:43) and the worked placeholder example (:157) now use `--filter-method {ids_methods}`. I also added a `{ids_methods}` entry to the placeholder list at :17, because the file did not define it.
