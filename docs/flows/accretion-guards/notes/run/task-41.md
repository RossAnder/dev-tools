Status: done — `.claude/layout.toml` is now listed in the local-mode exclude block description

```toml run-note
files_touched = ["claude/skills/tomlctl/references/flow.md"]

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 41"
result = "pass"
```

## What changed

`claude/skills/tomlctl/references/flow.md`: the list of what the exclude block covers now names `.claude/layout.toml` after the active-flow stores. `patterns()` in `tomlctl/src/flow/tracking.rs` still writes `/.claude/layout.toml`, and the store list it builds from `REPO_STORES` (which replaced `FLOW_DATA_FILES`) is backlog, inputs, owners and active-flow, matching the sentence.
