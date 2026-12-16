Status: done — nextest ids are classified by each test's last status line, so a test passing on retry is passed and flaky

```toml run-note
files_touched = [
  "tomlctl/src/gate/runner/cargo.rs",
  "tomlctl/tests/fixtures/gate_runner/cargo/nextest.log",
  "tomlctl/tests/fixtures/gate_runner/extract/cargo-nextest.ids",
  "tomlctl/tests/fixtures/gate_runner/extract/cargo-nextest.out",
]

[[checks]]
command = "tomlctl plan task-check --slug trustworthy-flow-runs --task 5"
result = "pass"

[[sources]]
url = "https://raw.githubusercontent.com/nextest-rs/nextest/main/nextest-runner/src/reporter/displayer/snapshots/nextest_runner__reporter__displayer__imp__tests__status_line_all_variants.snap"
claim = "nextest status words: pass PASS, LEAK, TIMEOUT-PASS, SLOW, SLOW + LEAK, SLOW+TMPASS, TRY n PASS, FLAKY n/m; fail FAIL, FAIL + LEAK, XFAIL, LEAK-FAIL, TIMEOUT, ABORT, SIG*, TRY n FAIL, TRY n FL+LK, TRY n LKFAIL, TRY n TMT, FLKY-FL n/m; the counter may be padded, as '(  1/100)'"
how_verified = "read the snapshot of every status-line variant and pinned each word in a unit test"
fetched_at = 2026-12-14
version = "nextest main"
```

## What changed

- `tomlctl/src/gate/runner/cargo.rs`: a new `nextest_final` reads every nextest status line into a map from test id to whether its last status passed; `failed_ids` and `passed_ids` take the failed and passed halves of it (libtest reading unchanged). The status set follows the plan's lists plus `SLOW + LEAK` and `SLOW+TMPASS`, which the nextest snapshot shows as final pass forms. `is_flaky_marker` now also counts a `TRY n PASS` line, so the fixture counts 2 markers (the retry line and the final `FLAKY 2/2`). Tests: the fixture test now expects two failed ids and two markers, the passed-ids test lists `a_flaky_case`, plus `a_test_that_passed_on_retry_is_not_failed` (the accept check) and `a_test_is_read_by_its_last_status_line`, which covers `FLKY-FL` after `TRY 2 PASS`, `TRY 2 TMT`, `FL+LK`, `SLOW+TMPASS`, `LEAK`, `TIMEOUT-PASS`, `XFAIL` and `SIGSEGV`.
- `nextest.log`: the invented `TRY 2 FLAKY 2/2` line is now nextest's `TRY 2 PASS`, and a final `FLAKY 2/2` line follows the Summary.
- `extract/cargo-nextest.out` and `.ids`: FAILED_COUNT 2 without the flaky case, FLAKY_MARKERS 2, and the 20-line tail of the new log.

judge and evaluate_proofs are untouched (D9). The task check applied rustfmt to cargo.rs.
