Status: done — plan contract and plan handover set take --new, and plan handover reopen <id> --why <text> is a new leaf

```toml run-note
files_touched = ["tomlctl/src/plan/records.rs", "tomlctl/src/cli/types/plan.rs", "tomlctl/src/plan/dispatch.rs", "tomlctl/tests/plan_records.rs", "tomlctl/tests/output_options.rs", "claude/skills/tomlctl/references/plan.md"]

[[deviations]]
what = "Added a second handover H2 (done = true) to the shared PLAN_STORE fixture in output_options.rs, and the reopen case reopens H2"
why = "every write case runs on its own fresh copy of the fixture, whose only handover H1 is undone, so a reopen of H1 would be refused; alternatives were a per-case fixture override (no such hook in Case) or skipping the case (the detail requires one)"
means = ""

[[tangential]]
kind = "debt"
area = "tomlctl/tests/capabilities.rs"
summary = "capabilities.rs lists `plan handover done --help` among the leaves it probes; `plan handover reopen` is not listed there yet"
why = "the capability-registration task in this milestone holds that file and may want the new leaf and the --new flags registered"

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml --all-targets"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"

[[checks]]
command = "grep -q 'Reopen' tomlctl/src/cli/types/plan.rs"
result = "pass"

[[checks]]
command = "test $(wc -l < claude/skills/tomlctl/references/plan.md) -le 600"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check (each edited .rs file)"
result = "pass"
```

## What changed

- `tomlctl/src/plan/records.rs`: `refuse_ided_rows` is now generic over the record (a noun and a lookup closure returning the stored headline text), so `decide`, `contract` and `handover_set` share it; its messages for decisions are unchanged. `contract` and `handover_set` refuse an id-carrying row under `--new` before any row is applied and now print `updated` like `decide`. `handover_set` still refuses a `done` key (checked in `upsert_handover`, untouched). New `handover_reopen`: refuses a blank `--why`, an unknown id and an undone handover; otherwise sets `done = false` and `note = "reopened: <why>"`, printing `{ok, id}`.
- `tomlctl/src/cli/types/plan.rs`: `--new` on `PlanContractArgs` and `PlanHandoverSetArgs`; `PlanHandoverOp::Reopen(PlanHandoverReopenArgs)` with a positional id, `--slug` and required `--why`. The pre-existing lane-check `--preflight` edit in this file is another task's and was left as found.
- `tomlctl/src/plan/dispatch.rs`: the `Reopen` arm.
- `tomlctl/tests/plan_records.rs`: `contract_new_*` (mints / refuses an id row and writes nothing), `contract_without_new_lists_id_carrying_rows_as_updated`, `handover_set_new_*` (mints and refuses an id row; still refuses `done`), `handover_reopen_*` (clears done with the note; refuses undone and unknown).
- `tomlctl/tests/output_options.rs`: a `plan handover reopen H2` write case, with H2 added to the fixture.
- `claude/skills/tomlctl/references/plan.md`: `--new` rows and the new envelopes for `plan contract` and `plan handover set`; `reopen` documented under `plan handover done`; the not-found verb list names `reopen`. 584 lines.

The nextest accept check and the `--help` check are gate-run; not run here.
