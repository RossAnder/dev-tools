# pytest

## -k matches keywords, not only node ids

`-k` names match case-insensitively as substrings of a test's keywords: its own name with parametrization id, its class, module and directory names, the names of markers applied to it or its parents, attributes set on the test function, and its `extra_keyword_matches`.

- url: https://docs.pytest.org/en/stable/reference/reference.html
- how_verified: Context7 /websites/pytest_en_stable; probed on pytest 9.2.0: `-k slow` selected a test marked slow whose node id lacks the word
- fetched_at: 2026-12-07
- version: 9.2.0
- from: v2-verify-early task 4

## -r report characters, and the last -r wins

`-r CHARS`: `p` passed, `P` passed with output, `a` all except `p`/`P`, `A` all, `N` resets; default `fE`; the last `-r` given replaces earlier ones.

- url: https://docs.pytest.org/en/stable/reference/reference.html
- how_verified: Context7 /websites/pytest_en_stable for the chars; probed on pytest 9.2.0: `-rA -rfE` printed no PASSED lines, `-rfE -rA` did, and `-vrA` works as a cluster
- fetched_at: 2026-12-07
- version: 9.2.0
- from: v2-verify-early task 4

## -x and --maxfail share one setting

`-x` stops after the first failure and `--maxfail=N` after N; the two share one setting and the last given wins, so a trailing `--maxfail=0` makes the run continue past failures.

- url: https://docs.pytest.org/en/stable/how-to/failures.html
- how_verified: Context7 /websites/pytest_en_stable for the flags; probed on pytest 9.2.0 for the last-wins order
- fetched_at: 2026-12-07
- version: 9.2.0
- from: v2-verify-early task 4
