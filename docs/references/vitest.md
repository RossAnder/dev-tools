# vitest

## Positional CLI filters match test file paths by substring

Positional CLI filters keep test files whose project-relative path contains the filter, case-insensitively, also comparing `relative(dir, filter)`; an absolute filter also matches by prefix.

- url: https://github.com/vitest-dev/vitest/blob/main/packages/vitest/src/node/projects/globProjectFiles.ts
- how_verified: Context7 /vitest-dev/vitest, source of filterTestFiles
- fetched_at: 2026-12-07
- version: vitest main
- from: v2-verify-early task 3

## -t is a regex over the full test name

`-t` / `--testNamePattern` / `--test-name-pattern` is a regex over the full name, suite names and title joined with ` > ` from Vitest 5 (a single space before).

- url: https://github.com/vitest-dev/vitest/blob/main/docs/config/testnamepattern.md
- how_verified: Context7 /vitest-dev/vitest docs
- fetched_at: 2026-12-07
- version: vitest 5
- from: v2-verify-early task 3

## JSON reporter shape

`testResults[].name` is the file path; `assertionResults[]` carry `ancestorTitles` (outermost first, may include an empty string), `title`, and `status` from StatusMap (`passed`, `failed`, `skipped`, `pending`, `todo`, `disabled`).

- url: https://github.com/vitest-dev/vitest/blob/main/packages/vitest/src/node/reporters/json.ts
- how_verified: Context7 /vitest-dev/vitest docs and source excerpt
- fetched_at: 2026-12-07
- from: v2-verify-early task 28
