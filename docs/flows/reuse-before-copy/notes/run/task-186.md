Status: done — the guard asks four options, YAML stubs use `#`, the ADR page names one home, and the fish status line is deleted

```toml run-note
files_touched = [
    "claude/commands/test-bootstrap.md",
    "claude/skills/documentation-conventions/references/adr-admission.md",
    "claude/config/statusline.fish",
]

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 186"
result = "pass"
```

## What changed

- `claude/commands/test-bootstrap.md`: the re-run guard offers upgrade-stack, refresh-part, remove and abort, with add-coverage-gates and refresh-showcase picked in a second question (skipped to add-coverage-gates after `--no-showcase`). The Phase 4 mention of refresh-showcase names that route. The recovery section names the guard and lists no options. YAML moved to the `#` stub marker, and a YAML file with the HTML form still counts as a stub.
- `claude/skills/documentation-conventions/references/adr-admission.md`: the ADR convention is declared in the config file when the repository has one, otherwise in the ADR README.
- `claude/config/statusline.fish`: deleted.
