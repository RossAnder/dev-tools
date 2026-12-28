Status: done — the review delta leaves out a handover field no finished run could have digested

```toml run-note
files_touched = ["tomlctl/src/plan/target.rs"]

[[reuse]]
need = "tell whether the finished digests cover a handover field"
found = ""
did = "new"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 117"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --lib -E 'test(the_delta_compares_each_target_with_the_latest_run_holding_it)'"
result = "pass"
```

## What changed

`tomlctl/src/plan/target.rs`: `review_delta` no longer reports a `handover:<id>.blocks` or `handover:<id>.ready_check` key when no finished digest holds any handover key for that field and one holds another key of the same handover. The new private `never_digested` holds that rule. The delta test gained a case for a digest holding only `handover:H1.action`, and one where a later digest holds `handover:H1.blocks` with another value.

The reproduce accept check is run by the gate, not here.
