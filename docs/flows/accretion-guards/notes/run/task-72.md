Status: done — whether a path is a file, a folder or a guessed folder is decided in one function

```toml run-note
files_touched = ["tomlctl/src/generated.rs", "tomlctl/src/concern_owners.rs"]

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 72"
result = "pass"
```

## What changed

- `tomlctl/src/generated.rs`: added `PathKind` and `path_kind`, which hold the rule of trailing slash, then disk, then extension; `is_folder` is now built on it.
- `tomlctl/src/concern_owners.rs`: `path_globs` matches on `path_kind` and no longer tests the slash or the disk itself. The comment on why a guessed folder also gets the plain glob is kept, shortened to the arm it explains.
