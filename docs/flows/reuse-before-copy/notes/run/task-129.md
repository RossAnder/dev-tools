Status: done — `capabilities` now reads mutex groups from clap alone, and its output is unchanged

```toml run-note
files_touched = [
  "tomlctl/src/capabilities.rs",
  "tomlctl/tests/capabilities.rs",
  "claude/skills/tomlctl/references/capabilities.md",
]

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 129"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^capabilities::/) and test(/mutex/)'"
result = "pass"
```

## What changed

- `tomlctl/src/capabilities.rs`: `MUTEX_GROUPS`, the loop that merged it, its path test and the
  `SHAPE_FLAGS` import are gone. `describe_mutex_groups` takes only the command, and its doc comment
  says a mutex declared with `conflicts_with` alone is not listed. The `items list` unit test's
  message names the `ArgGroup`, and its comment about the fallback is deleted.
- `tomlctl/tests/capabilities.rs`: the two doc comments no longer name the table.
- `claude/skills/tomlctl/references/capabilities.md`: the `mutex_groups` entry no longer tells an
  author to update two sources, and says what is not listed.

Every non-empty `mutex_groups` value was compared between the installed binary, which still has the
table, and the newly built one: they are identical, `items list`, `review stats` and `plan probes`
included.
