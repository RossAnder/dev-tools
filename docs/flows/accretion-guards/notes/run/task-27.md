Status: done — a file entry touches a glob only when the glob matches it; folder entries are unchanged

```toml run-note
files_touched = [
  "tomlctl/src/generated.rs",
  "tomlctl/src/concern_owners.rs",
  "claude/skills/tomlctl/references/generated.md",
  "claude/skills/tomlctl/references/owners.md",
]

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 27"
result = "pass"
```

## What changed

- `tomlctl/src/generated.rs`: `PathGlobs::new` takes the repository root and keeps it. `touches`
  applies `folder_holds` only when the new `is_folder` says the entry is a folder: a trailing slash
  or a directory on disk is one, a file on disk is not, and a path not on disk is one when its last
  segment has no extension. `folder_holds` itself is unchanged. Two `glob_entry` tests cover paths
  on disk and paths not on disk.
- `tomlctl/src/concern_owners.rs`: the root is passed from `load` and `append_all` down to
  `PathGlobs::new`. `parse_new` has no root and discards the globs after checking that they parse,
  so it passes an empty path. One `glob_entry` test covers owner `paths`. The `record_each` change
  in this file's diff was there before this task.
- `claude/skills/tomlctl/references/generated.md` states the rule, and `owners.md` links to it.

No caller of `touched`, `touching_entries` or `outputs_of` changed.

## Limits of the rule

- A new folder whose name holds a dot has to be written with a trailing slash (`schema/v1.2/`) until
  it exists. The reference says so.
- On a case-sensitive file system, a case variant of an existing dotted folder (`Schema/V1.2`) is
  not found on disk, so it reads as a file.
