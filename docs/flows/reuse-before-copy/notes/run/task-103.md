Status: done — `review triage` finds the run `--run` names through `store::find_run`, and an unknown one is `not_found`

```toml run-note
files_touched = ["tomlctl/src/review/triage.rs", "tomlctl/tests/review_triage.rs"]

[[provides]]
symbol = "review triage refusal of an unknown --run"
path = "tomlctl/src/review/triage.rs"
use = "what `review triage` answers when --run names no run, with --picks or --convert"
changed = "the kind is not_found with the store's path, not validation, and the words are `review triage: no run <id> in this store`"

[[reuse]]
need = "find the run --run names, refusing an unknown one"
found = "tomlctl/src/review/store.rs find_run"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 103"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^review_triage::/)'"
result = "pass"
```

## What changed

- `tomlctl/src/review/triage.rs`: `picks_run` and `target_run` take the store's path and call `store::find_run` for the run `--run` names. The refusal of a finished run and its words are unchanged, as is the lookup of the run an advisory itself names.
- `tomlctl/tests/review_triage.rs`: `convert_refuses_a_finished_run` asserts the shared words for an unknown run, and that its kind is `not_found`.

The reproduce-status accept check is the gate's and was not run here.
