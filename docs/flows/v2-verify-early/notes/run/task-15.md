Status: done — plan run gate evaluates proofs, marks pre_gate rounds and base = "skip" commands from a list runner's run directory

```toml run-note
files_touched = ["tomlctl/src/plan/gate/record.rs", "tomlctl/src/plan/schema.rs", "tomlctl/tests/plan_run_records.rs", "claude/skills/tomlctl/references/plan-run.md"]

[[deviations]]
what = "A proof's verdict is stored as a command row of the gate round (command = the accept check, source = accept:<task>:<n>, no log), and `not_run` was added to the CommandOutcome vocabulary for it; round_outcome treats a not_run row as non-failing, and a caller row giving not_run is refused"
why = "The design names the outcome and the source but not the record shape. A row in commands lets the fix round, check_accept and the narrow list treat a failed proof exactly as a failed gate-owned accept check with no change to list.rs; a separate proofs array would have needed every reader taught about it. Alternative weighed: a [[gate_round.proofs]] array (cleaner separation, but narrow_list and the accept check would ignore failed proofs)."
means = "design/verify.md#gate-record leaves the representation open"

[[deviations]]
what = "The new keys bump the plan store's stamp to 9 (PROOF_SCHEMA_VERSION), written only when a store holds pre_gate, a not_run row, or a command with source, tier or base"
why = "The schema module's rule is that a binary predating a key refuses the store rather than dropping it; a schema 8 binary would also refuse the not_run outcome outright. Stores without the keys keep their old stamp."
means = ""

[[deviations]]
what = "Each command of a run-directory call also stores its `tier`, so pre_gate is recomputed correctly after a --rerun merge"
why = "pre_gate is defined over every failing command of the run, and a --rerun call's list.toml need not list the commands it does not name"
means = ""

[[deviations]]
what = "A proof whose covering gate timed out is not_run, not fail"
why = "A timed-out suite's .log.passed is partial, so a missing id there proves nothing; the round is already timeout or fail on the gate itself"
means = ""

[[deviations]]
what = "tomlctl/src/plan/gate/blocks.rs is unchanged; the run-directory reader lives in record.rs"
why = "blocks.rs parses the text into rows and needs nothing new; the list.toml, .log.passed and .log.ids reading belongs with the record that consumes it"
means = ""

[[tangential]]
kind = "debt"
area = "claude/skills/tomlctl/references/plan-store.md"
summary = "plan-store.md, which plan-run.md cites for the gate_round keys, does not yet list pre_gate, the command keys source, tier and base, the not_run outcome or the stamp 9"
why = "A reader of the store's key reference misses the new optional keys; this task did not hold that file"

[[tangential]]
kind = "debt"
area = "tomlctl/src/plan/gate/list.rs"
summary = "narrow_list labels a failed proof row's entry `source = round:<n>` because the proof is not in the full list's commands; it could read the row's stored source (accept:<task>:<n>) instead"
why = "The fix round's narrow list would then name the accept entry the failure came from, as it does for a gate-owned accept check that is a command"

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml --all-targets"
result = "pass"

[[checks]]
command = "cargo clippy --manifest-path glimpse/Cargo.toml"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check tomlctl/src/plan/gate/record.rs tomlctl/tests/plan_run_records.rs tomlctl/src/plan/schema.rs"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-tests=fail -E 'test(/^plan_run_records::/)'"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests plan::schema::tests plan::gate::record::tests"
result = "pass"
```

## What changed

- `tomlctl/src/plan/schema.rs`: `GateRound.pre_gate` (written only when true) and `GateCommand.source`, `tier` and `base` (each written only when non-empty), parsed and written; `CommandOutcome::NotRun` (`not_run`); `PROOF_SCHEMA_VERSION = 9` and `holds_proof_shapes`, which stamp a store holding any of them. There is a new unit test, `each_proof_shape_round_trips_and_stamps_its_tier`.
- `tomlctl/src/plan/gate/record.rs`: when `--blocks` names a file whose directory holds `list.toml` and at least one `<id>.log.passed`, the record:
  - gives each command its list tier;
  - marks a `fail` command `base = "skip"` when every path its log names exists in the working tree and is absent at `HEAD`. Each path is resolved against the command's `cd` or `--cwd`, the workspace root of its `--manifest-path`, or the manifest directory;
  - on a full run, evaluates each gate-list proof against its gate's `.log.passed` and `.log.ids`, using the gate log's binaries when a pattern needs one.

  `pre_gate` is recomputed after every merge. A run directory without a list or passed files, `--ndjson`, stdin and `--base` record as before. The printed object adds `pre_gate`, plus per command `source`, `summary` and `base`, only when they are set.
- `tomlctl/tests/plan_run_records.rs`: 12 tests. The `proof_*` tests cover a pass, a missing match, a failed match, a gate that did not run, a flaky pass and the no-list case. The `pre_gate_*` tests cover a cheap-only failure, a suite failure and `pre_gate_proof_only_failure_is_never_marked`. The `base_skip_*` tests cover a path new against `HEAD`, a path present at `HEAD` and `base_skip_no_path_named_keeps_its_base_rerun`; the two that need git skip without it.
- `claude/skills/tomlctl/references/plan-run.md`: a "Run directories" section under `plan run gate` documents tier, proofs, `pre_gate`, `base = "skip"` and stamp 9. The outcome rule, the `--ndjson` outcomes and the printed object are updated.

I ran the narrow `plan_run_records` nextest, although the view marks it `Run by: gate`, because the task's detail asks for it before returning. It passed: 96 of 96. The `io.rs` clippy warning predates this task and names a file I do not hold.
