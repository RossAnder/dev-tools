Status: done — a test pins the precedent entries and constraint of a row folded from several owned findings

```toml run-note
files_touched = ["tomlctl/tests/review_schedule.rs"]

[[reuse]]
need = "schedule owned findings and read the minted spec"
found = "tomlctl/tests/review_schedule.rs owned_bug_spec, bug, scheduled_ref, spec, strings"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 50"
result = "pass"
```

## What changed

`tomlctl/tests/review_schedule.rs`: added `owners_of_folded_findings_are_listed_once_each` before `doc_cleanup`. Three findings on `src/a.rs` fold into one row; the test asserts the precedent is one `extend` entry and one `call` entry, and that the second constraint names `src/a.rs` as improvable. `owned_bug_spec` mints a single finding only, so the test builds its own three and calls the other helpers.
