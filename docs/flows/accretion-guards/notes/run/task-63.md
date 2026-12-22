Status: done — the legacy-pointer advisory now names the command that registers the flow

```toml run-note
files_touched = ["tomlctl/src/flow/active.rs"]

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 63"
result = "pass"
```

## What changed

`tomlctl/src/flow/active.rs`: the advisory in `maybe_warn_legacy` now tells the user to register the flow with `tomlctl flow active add --slug <slug>` and then delete the file. The module doc comment says the warning names that command.

The task check exited 0 with one pass and two `noise` outcomes: the lint and the narrow test build both failed to compile on `tomlctl/src/review/cells/append.rs` (`common_dir` not in scope), which a sibling task holds. Neither ran over this edit, so the gate has to compile and test it.
