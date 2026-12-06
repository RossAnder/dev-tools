# xunit

## v3 4.0 renamed the Microsoft.Testing.Platform report switches

xUnit.net v3 4.0 renamed the MTP report switches `-report-junit` to `-report-xunit-junit` (and ctrf, nunit, xunit likewise); `-report-xunit-trx` and `-report-xunit-html` are unaffected.

- url: https://xunit.net/releases/v3/4.0.0
- how_verified: Context7 /websites/xunit_net query on the MTP options
- fetched_at: 2026-12-07
- version: xunit.v3 4.0.0
- from: v2-verify-early task 5

## Microsoft.Testing.Platform options

`--filter-method` takes several values with one switch; `--stop-on-fail on|off`; report file names must be file names only, written under the results directory.

- url: https://xunit.net/docs/getting-started/v3/microsoft-testing-platform
- how_verified: Context7 /websites/xunit_net query on the MTP options table and its notes
- fetched_at: 2026-12-07
- version: xunit.v3
- from: v2-verify-early task 5
