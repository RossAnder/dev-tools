Status: done — platform_of reads the inherited DOTNET_TEST_RUNNER, MTP module regex accepts 'Zero tests ran', mtp.trx has TestDefinitions

```toml run-note
files_touched = ["tomlctl/src/gate/runner/dotnet.rs", "tomlctl/tests/fixtures/gate_runner/dotnet/mtp.trx"]

[[checks]]
command = "tomlctl plan task-check --slug trustworthy-flow-runs --task 8"
result = "fail"
```

## What changed

- `dotnet.rs`: `platform_of_variable` became the pure `platform_of(env, inherited)`; the command's own assignment wins, then the inherited `DOTNET_TEST_RUNNER` (read in `recognise` with `std::env::var`), then `global.json`. `MTP_MODULE` now also matches `Zero tests ran`. Added tests `the_platform_comes_from_the_inherited_environment` and `a_zero_test_module_line_is_read`.
- `mtp.trx`: added `TestDefinitions` with `UnitTest` (storage) and `TestMethod` (className, name) for t1 to t5.

## Checks

The task check formatted the file (fixed). Its lint, narrow and both accept checks came back `noise`: the crate does not compile because of siblings' in-flight edits in `plan/gate/list.rs` and `record.rs` (`closing_run`, `Closing` missing). My new tests did not run, so the gate must run them. I recorded the task-check result as `fail` since it did not exit 0 for that reason only.
