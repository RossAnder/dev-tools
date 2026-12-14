Status: done — capability, subcommand and test registries match the cut CLI

```toml run-note
files_touched = ["tomlctl/src/cli/types/mod.rs", "tomlctl/tests/capabilities.rs", "tomlctl/README.md", "tomlctl/tests/output_options.rs"]

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 63"
result = "pass"
```

## What changed

- `tomlctl/src/cli/types/mod.rs`: removed from FEATURES every capability whose verb or flag is gone (the listed cut ones plus infer_prefix, dedupe_by, dedup_id_auto, find_duplicates_across, flow_init, apply_id_prefix, flow_record_row_task); removed `array-append` and `integrity` from SUBCOMMANDS, since neither exists in the CLI. Kept update_ref, reconcile_counts, agent_context, id_high_water, which still have a live verb or flag.
- `tomlctl/tests/capabilities.rs`: same removals in the expected list; dropped cut leaves from the read/write `--help` snapshot lists and the strict-read cases; deleted the tests whose subject is a cut verb or flag.
- `tomlctl/README.md`: removed the cut rows from the capabilities sample and the feature table, and the `render_needed` mention in the backlog_reconcile row.
- `tomlctl/tests/output_options.rs`: removed every cut leaf's case and the three cut reads in the bad-`--get` test; the fixture now seeds the tasks flow with `stage_tasks_flow` and `flow active add` instead of `flow init` and `tasks render`; dropped the unused export-ledger constant and stale fixture comments. The `v1_category` strip already in the working tree is untouched.
