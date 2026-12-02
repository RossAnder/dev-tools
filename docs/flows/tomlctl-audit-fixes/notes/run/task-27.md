Status: done — --new added to the plan contract and plan handover set calls in write-and-prove.md

```toml run-note
files_touched = ["claude/skills/plan-v2-engine/references/write-and-prove.md"]

[[checks]]
command = "grep -q 'plan contract ... --new' write-and-prove.md"
result = "pass"

[[checks]]
command = "grep -q 'plan handover set ... --new' write-and-prove.md"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"
```

## What changed
In write-and-prove.md both commands now end with `--new`, each followed by one sentence saying `--new` refuses a row that carries an id. Net four added lines. elaborate.md was left alone.
