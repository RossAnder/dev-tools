Evidence for backlog item B-44dc96b7: the plan lane check refuses any worker write target that has a .sha256 sidecar beside it, so a worker cannot be granted .claude/ui-capture.toml even though the UI layout step assigns it that write

Directory: `.claude/backlog-evidence/B-44dc96b7/`

Pointers:

- `tomlctl/src/plan/holders.rs:102`
