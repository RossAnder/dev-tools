Status: done — resolve_at rebuilds --at from components so forward slashes reach mklink as backslashes

```toml run-note
files_touched = ["tomlctl/src/gate/base.rs"]

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 16"
result = "pass"
```

## What changed

`tomlctl/src/gate/base.rs`: `resolve_at` now collects the joined path's components into a `PathBuf` before stripping the verbatim prefix, so the platform separator is used. Added tests `at_separators_become_backslashes` (Windows) and `at_separators_are_kept` (other platforms). The edit was already in place when this run started; this run verified it and ran the task check (4 pass).
