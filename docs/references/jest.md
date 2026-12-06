# jest

## --json with --outputFile

`jest --json` with `--outputFile` writes the JSON results to that file; `--json` sends other output to stderr.

- url: https://github.com/jestjs/jest/blob/main/packages/jest-core/src/runJest.ts
- how_verified: Context7 /jestjs/jest source and docs/CLI.md
- fetched_at: 2026-12-07
- version: jest main
- from: v2-verify-early task 3

## Jest 30 renamed --testPathPattern

Jest 30 renamed `--testPathPattern` to `--testPathPatterns`, which takes several patterns.

- url: https://github.com/jestjs/jest/blob/main/docs/UpgradingToJest30.md
- how_verified: Context7 /jestjs/jest docs
- fetched_at: 2026-12-07
- version: jest 30
- from: v2-verify-early task 3
