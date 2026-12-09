Status: done — the report-argument unit test now expects the dotnet runner's current report templates

```toml run-note
files_touched = ["tomlctl/src/gate/runner/mod.rs"]

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 56"
result = "pass"
```

## What changed

`tomlctl/src/gate/runner/mod.rs`, test `report_arguments_are_filled_for_a_path`: the vstest expectation is now `--logger 'trx;LogFilePrefix=a.trx'`. The mtp expectation is now `--results-directory '/run/dir' --report-xunit-trx`, with no filename argument, matching `MTP_REPORT` in `gate/runner/dotnet.rs`. The task named only the TRX prefix, but the mtp assertion was stale in the same way. Both edits are test expectations only, and `dotnet.rs` is unchanged. The task check passed with 4 passes and no failures.
