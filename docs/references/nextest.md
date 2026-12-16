# nextest

## Filterset default matchers

`test()` defaults to contains (`~`), `package()` and `binary()` default to glob (`#`); `=` is equality, `~` contains, `/re/` matches any part (regex crate), `#glob` the full name (globset). `binary()` matches the binary name, which for unit tests is the crate name.

- url: https://github.com/nextest-rs/nextest/blob/main/site/src/docs/filtersets/reference.md
- how_verified: Context7 /nextest-rs/nextest, Name matchers and Basic predicates sections; the runner module's narrows tests cite it
- fetched_at: 2026-12-07
- version: cargo-nextest 0.9.133
- from: v2-verify-early task 2

## Filterset operator precedence

Tightest first: `()`, `not`/`!`, `and`/`&`/`-`, `or`/`|`/`+`; left to right within a group.

- url: https://github.com/nextest-rs/nextest/blob/main/site/src/docs/filtersets/reference.md
- how_verified: Context7 /nextest-rs/nextest, Operator precedence section with its worked examples
- fetched_at: 2026-12-07
- version: cargo-nextest 0.9.133
- from: v2-verify-early task 2

## Several filtersets, substring filters and --exact

Several `-E` filtersets run their union; with substring filters after `--`, the union of filtersets is intersected with the union of the substring filters; `--exact` makes the names after `--` match whole.

- url: https://github.com/nextest-rs/nextest/blob/main/site/src/docs/filtersets/index.md
- how_verified: Context7 /nextest-rs/nextest, About filtersets and Selecting tests (--skip and --exact) sections
- fetched_at: 2026-12-07
- version: cargo-nextest 0.9.133
- from: v2-verify-early task 2

## Status-line words

Passing words: `PASS`, `LEAK`, `TIMEOUT-PASS`, `SLOW`, `SLOW + LEAK`, `SLOW+TMPASS`, `TRY n PASS`, `FLAKY n/m`. Failing words: `FAIL`, `FAIL + LEAK`, `XFAIL`, `LEAK-FAIL`, `TIMEOUT`, `ABORT`, `SIG*`, `TRY n FAIL`, `TRY n FL+LK`, `TRY n LKFAIL`, `TRY n TMT`, `FLKY-FL n/m`. The counter may be padded, as `(  1/100)`.

- url: https://raw.githubusercontent.com/nextest-rs/nextest/main/nextest-runner/src/reporter/displayer/snapshots/nextest_runner__reporter__displayer__imp__tests__status_line_all_variants.snap
- how_verified: read the snapshot of every status-line variant and pinned each word in a unit test
- fetched_at: 2026-12-14
- version: nextest main
- from: trustworthy-flow-runs task 5
