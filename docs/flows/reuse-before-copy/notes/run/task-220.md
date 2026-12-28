Status: done — the registry's sidecar is named through `sidecar_name`, and `capabilities` reports six more closed vocabularies

```toml run-note
files_touched = [
  "tomlctl/src/capabilities.rs",
  "tomlctl/src/plan/commit_paths.rs",
  "tomlctl/src/plan/duplicates.rs",
  "tomlctl/src/plan/mod.rs",
  "tomlctl/src/plan/page.rs",
  "tomlctl/src/plan/records.rs",
]

[[provides]]
symbol = "capabilities::SCOPED_ENUM_VALUES"
path = "tomlctl/src/capabilities.rs"
use = "the vocabularies of flags checked after parsing, as `capabilities` reports them"
changed = "`inputs list --kind` and `--ledger`, `plan duplicates --for`, `plan run finish --outcome`, `plan page --kind` and `plan emit commit-paths --for` now report type `enum` with their `values`, where they reported `string`"

[[provides]]
symbol = "plan::DUPLICATES_ROLES"
path = "tomlctl/src/plan/duplicates.rs"
use = "the `plan duplicates --for` vocabulary"
changed = ""

[[provides]]
symbol = "plan::FINISH_OUTCOMES"
path = "tomlctl/src/plan/records.rs"
use = "the outcomes `plan run finish` accepts, which leave out `abandoned`"
changed = ""

[[provides]]
symbol = "plan::PAGE_KINDS"
path = "tomlctl/src/plan/page.rs"
use = "the `plan page --kind` vocabulary"
changed = ""

[[provides]]
symbol = "plan::COMMIT_KINDS"
path = "tomlctl/src/plan/commit_paths.rs"
use = "the `plan emit commit-paths --for` vocabulary"
changed = ""

[[reuse]]
need = "name a store's sidecar file"
found = "tomlctl/src/integrity.rs sidecar_name"
did = "called"

[[reuse]]
need = "report a flag's vocabulary in capabilities"
found = "tomlctl/src/capabilities.rs SCOPED_ENUM_VALUES"
did = "extended"

[[reuse]]
need = "the vocabularies of `inputs list`"
found = "tomlctl/src/inputs.rs KINDS and LEDGERS"
did = "called"

[[reuse]]
need = "a shared vocabulary constant for each of four plan verbs"
found = "tomlctl/src/plan/view.rs VIEW_ROLES"
did = "followed"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 220"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- capabilities::tests"
result = "pass"
```

## What changed

- `plan/commit_paths.rs`: `flow_scope` builds the registry's two entries from `REGISTRY_STORE` and `sidecar_name`, and the imports of `active_flow_path` and `sidecar_path` are gone. The `--for` check and its refusal read `COMMIT_KINDS`.
- `plan/duplicates.rs`: the `--for` check and its refusal read `DUPLICATES_ROLES`.
- `plan/records.rs`: `finish_outcome` filters and refuses through `FINISH_OUTCOMES`.
- `plan/page.rs`: the table pairing names with page kinds became two name constants, which `PAGE_KINDS` and the match on `--kind` both read.
- `plan/mod.rs`: re-exports the four constants beside `VIEW_ROLES`.
- `capabilities.rs`: six rows, and their branches in `scoped_enum_values_match_their_validators`.

Every refusal message keeps its words. The integration tests of these verbs were left to the gate.
The test build printed one dead-code warning, on `MutationPlan::new_doc`, a struct in none of this task's files.
