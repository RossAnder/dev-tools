Status: done — three carriers' pre-flight step 2 now uses one `tomlctl capabilities --require` call

```toml run-note
files_touched = ["claude/commands/implement-v2.md", "claude/commands/apply-v2.md", "claude/commands/plan-v2.md"]

[[checks]]
command = "grep capabilities --require in the three carriers"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"
```

## What changed

Each carrier's step 2 replaces the `--get subcommands` / `--get features` pair with `tomlctl capabilities --require <list>` (current names plus `capabilities_require`; implement-v2 also `lane_check_preflight`, `gate_blocks_strict`, `run_report_include`, `handover_reopen`, `path_folder_entries`; apply-v2 adds `review_schedule_constraint`; plan-v2 adds `plan_records_new`). Exit 1 or 2 is read as a stale binary: print the error, name `cargo install --path tomlctl`, stop. The original stop-message tails were kept.
