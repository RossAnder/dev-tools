# dotnet-test

## Choosing the test runner

`global.json` `test.runner` takes `Microsoft.Testing.Platform` or `VSTest`, VSTest being the default; from .NET 11 `DOTNET_TEST_RUNNER` takes either value case-insensitively and overrides `global.json`, an empty or unrecognised value falling back to `global.json`.

- url: https://learn.microsoft.com/en-us/dotnet/core/tools/dotnet-test
- how_verified: read the Choose a test runner section of the page (ms.date 2026-11-10)
- fetched_at: 2026-12-07
- version: .NET 10 SDK and later
- from: v2-verify-early task 5

## Microsoft.Testing.Platform mode: forwarded arguments, results directory and exit codes

MTP mode forwards unrecognised tokens to the test application, and `--` marks them unambiguously; `--results-directory` sets where reports go; `--maximum-failed-tests` stops the run with exit 13 (.NET 11, MTP 2.4); a run that selects no test exits 8.

- url: https://learn.microsoft.com/en-us/dotnet/core/tools/dotnet-test-mtp
- how_verified: read the Options, Forward arguments and Whole-run minimums sections (ms.date 2026-11-19)
- fetched_at: 2026-12-07
- version: .NET 10 SDK and later
- from: v2-verify-early task 5

## VSTest mode: exit codes, no-match behaviour and the TRX logger

VSTest exits only 0 or 1, exits 0 with a warning when no test matches unless `RunConfiguration.TreatNoTestsAsError` is true, takes inline RunSettings after `--`, and writes a TRX log with `--logger trx;LogFileName=<f>` relative to the results directory.

- url: https://learn.microsoft.com/en-us/dotnet/core/tools/dotnet-test-vstest
- how_verified: read the Options, Exit codes and Examples sections (ms.date 2026-11-10)
- fetched_at: 2026-12-07
- from: v2-verify-early task 5

## VSTest --filter escaping

A VSTest `--filter` value escapes `\ ( ) & | = ! ~` with a backslash, and a comma in a `FullyQualifiedName` as `%2C`; xUnit supports `FullyQualifiedName`, `DisplayName` and `Traits`.

- url: https://learn.microsoft.com/en-us/dotnet/core/testing/selective-unit-tests
- how_verified: read the Character escaping section
- fetched_at: 2026-12-07
- from: v2-verify-early task 5
