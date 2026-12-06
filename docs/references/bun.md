# bun

## bun test filters

Positional filters are substring matches on test file paths; `-t` / `--test-name-pattern` is a regex over the name prefixed by parent `describe` labels separated by spaces.

- url: https://github.com/oven-sh/bun/blob/main/docs/test/discovery.mdx
- how_verified: Context7 /oven-sh/bun docs
- fetched_at: 2026-12-07
- from: v2-verify-early task 3

## bun test writes a JUnit report beside its console output

`bun test --reporter=junit --reporter-outfile=<path>` writes a JUnit report and leaves console output unchanged.

- url: https://github.com/oven-sh/bun/blob/main/docs/test/reporters.mdx
- how_verified: Context7 /oven-sh/bun docs
- fetched_at: 2026-12-07
- from: v2-verify-early task 3

## JUnit suites are nested by default

`bun test --reporter=junit` by default (`junitSuites = nested`) gives each `describe` block its own `<testsuite>` nested inside its file's `<testsuite>`; `--reporter-junit-suites=flat` gives one testsuite per file with names prefixed by block names.

- url: https://github.com/oven-sh/bun/blob/main/docs/test/reporters.mdx
- how_verified: Context7 /oven-sh/bun docs query
- fetched_at: 2026-12-07
- from: v2-verify-early task 28
