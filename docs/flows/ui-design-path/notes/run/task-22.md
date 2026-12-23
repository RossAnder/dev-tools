Status: done — added the `/design` command, its pre-flight row and its carrier-test entry

```toml run-note
files_touched = ["claude/commands/design.md", "claude/skills/flow-preflight/SKILL.md", "tomlctl/src/cli/dispatch/tests/carriers.rs"]

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 22"
result = "pass"
```

## What changed

- `claude/commands/design.md` (new): a thin carrier with `argument-hint`, a Bindings table for `--area <name>` and the free text, the `design` pre-flight row and the `design-language` skill.
- `claude/skills/flow-preflight/SKILL.md`: the `design` row, checks 1 to 4, own names `design_home,capture_check`. `tomlctl capabilities --require design_home,capture_check` exits 0 with the installed binary.
- `tomlctl/src/cli/dispatch/tests/carriers.rs`: `design.md` requires `flow-preflight` and `design-language`.

The new command is linked into the Claude config dir only after `scripts/link-claude.sh` runs.
