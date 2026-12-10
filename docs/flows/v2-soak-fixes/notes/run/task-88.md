Status: done — added the carrier capability-list test module and registered it

```toml run-note
files_touched = ["tomlctl/src/cli/dispatch/tests/carrier_capabilities.rs", "tomlctl/src/cli/dispatch/tests/mod.rs"]

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 88"
result = "pass"
```

## What changed

- `carrier_capabilities.rs` (new): one test reads the `--require` lists from the implement-v2 and apply-v2 carriers, asserts apply-v2's list holds every implement-v2 name, and asserts every name is reported by the capabilities verb. The verb also accepts SUBCOMMANDS (plan, review, tasks), so the test checks FEATURES or SUBCOMMANDS.
- `mod.rs`: registered `mod carrier_capabilities;`; the formatter sorted it to the top of the list.
