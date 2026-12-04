Status: done — plan-engine.md gate and visual rules now match plan next's code

```toml run-note
files_touched = ["claude/skills/tomlctl/references/plan-engine.md"]

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "fail"
```

## What changed

`claude/skills/tomlctl/references/plan-engine.md`: the `gate` rule now reads "a narrow run that passed or failed only on base failures a `base` acceptance names"; the `visual` rule now reads "no `visual:<id>` run that finished `ok` started after the latest gate run".

## Check

55 of 56 dispatch tests passed. The one failure, `lint::workflow_scripts_logic_passes_under_node`, concerns the Workflow scripts and their harness test (`claude/workflows/*`), which other workers hold and have modified in flight. It is unrelated to this markdown edit.
