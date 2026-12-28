Status: done — the help of `plan run gate --json` and its plan-run.md row now say what the reader takes

```toml run-note
files_touched = ["tomlctl/src/cli/types/plan.rs", "claude/skills/tomlctl/references/plan-run.md"]

[[reuse]]
need = "wording for a --json flag that takes JSON, stdin or a file"
found = "tomlctl/src/cli/types/plan.rs help of the request --json flag"
did = "followed"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 84"
result = "pass"
```

## What changed

- `tomlctl/src/cli/types/plan.rs`: the help of the `--json` flag of `plan run gate` says it takes a JSON object, `-` for stdin or `@<path>` for a file.
- `claude/skills/tomlctl/references/plan-run.md`: the `--json` row of the `plan run gate` table says the same.
