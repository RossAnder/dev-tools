Status: done — a reopened finding takes the route of the row that reopened it; the new tests are written but have not run, because another file breaks their binary

```toml run-note
files_touched = ["tomlctl/src/review/resolve.rs", "tomlctl/tests/review_resolve.rs", "tomlctl/tests/review_digest.rs"]

[[reuse]]
need = "deciding which verdicts a finding stands on"
found = "tomlctl/src/review/verdict.rs settle"
did = "called"

[[tangential]]
kind = "defect"
area = "tomlctl/tests/plan_checkpoint.rs"
summary = "direction_lists_an_agreed_milestone_whose_work_is_gone passes a bare { let mut early = ...; early } block inside json!, which the macro reads as an object, so the whole `it` test binary fails to compile"
why = "no integration test can compile or run until it is fixed, and the milestone's gate will fail on it"
proposal = "bind `early` with a let before the call and name it in the array"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 112"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast -E 'test(/^review_(resolve|digest)::/)'"
result = "fail"
```

## What changed

- `tomlctl/src/review/resolve.rs`: the `Reopened` arm of `apply` sets the target's `route` to the
  reopening row's before the tier is stamped, so `settle` reads the verdicts just copied. A contested
  target is untouched.
- `tomlctl/tests/review_resolve.rs`: one test reopens a target across routes in both directions and
  checks its route; another checks that a contested target keeps its route.
- `tomlctl/tests/review_digest.rs`: one test links a confirmed panel-routed duplicate to a refuted
  verifier-routed defect and expects it under `confirmed_defects`.

## What was checked, and what was not

The test run failed at compile time, three times, only on `tomlctl/tests/plan_checkpoint.rs`, a file
this task does not hold, whose holder (task 111) is already `done`. So the new tests have never been
compiled or run in the crate. The task check does not catch this, since its clippy form leaves out
test targets.

In their place, the finding's scenario was run by hand on a seeded store, with the installed binary
and with the debug binary built after the fix, verifier to panel and panel to verifier:

- the installed binary left F1 on its old route and `review digest` listed it under `refuted_defects`;
- the fixed binary moved F1 to the other route and listed it under `confirmed_defects`.

`review stats` was not run by hand; it reads the route through the same `settle`.
