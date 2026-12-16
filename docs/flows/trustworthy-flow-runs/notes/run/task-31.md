Status: done — an accept now keeps its round failed when the run holds a failure the accept never named

```toml run-note
files_touched = ["tomlctl/src/plan/gate/verdict.rs"]

[[deviations]]
what = "A failure the accept does not name returns the same Standing::Failed the non-accept path builds, with routed_base_only from only_routed_base, and the per-command base-waiver rule was factored out of only_routed_base into routed_base so both paths share it"
why = "The detail excepts routed base failures 'as the non-accept path treats them'; sharing the one predicate keeps the rule stated once in verdict.rs. routed_base_only is computed rather than hard-coded false, though it is always false here since an unnamed non-base failure exists"
means = ""

[[checks]]
command = "tomlctl plan task-check --slug trustworthy-flow-runs --task 31"
result = "pass"
```

## What changed

`tomlctl/src/plan/gate/verdict.rs`:

- `run_standing` now computes `stands_for`, `only_routed_base` and the `Failed` standing before the accept branch. Inside it, a row of the run that is `fail` or `timeout`, that no accept entry names (exact text, or a full command the row's text stands for, the same matching `check_accept` uses), and that is not a base failure a `base` acceptance waives, returns `Failed`. Otherwise behaviour is unchanged: named failures and held commands settle as before, and unjudged proofs are still owed until a passing row.
- New `routed_base` holds the per-command base-waiver rule; `only_routed_base` calls it.
- Doc comment of `run_standing` states the rule.
- New test `an_accept_does_not_hide_a_failure_merged_after_it`: accepted run stands Accepted; the same run with an unnamed failed or timed-out row merged in stands Failed; naming both stands Accepted.
