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
