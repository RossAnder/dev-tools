Status: done — scoped and incomplete review runs no longer count as covering what they never read, and the missing checkpoint and coverage tests are in place

```toml run-note
files_touched = ["tomlctl/src/review/bounds.rs", "tomlctl/tests/review_runs.rs", "tomlctl/tests/plan_checkpoint.rs"]

[[deviations]]
what = "The scope check leaves out the records of every flow (`.claude/flows/`, `docs/flows/`, the backlog and inputs stores), not only those of the reviewed flow."
why = "`coverage` is not given the flow's slug, and passing it in means editing both callers, which are outside this task's files. No code review reads another flow's records either."
means = "leave out the flow's own records"

[[deviations]]
what = "Whether an incomplete run left a scope file unsliced is worked out in `bounds.rs` from the files at the run's `head`, not through `coverage_accounting`."
why = "`coverage_accounting` loads the run's lens catalogue, so a catalogue that changed since the run would fail `plan checkpoint`, and it lists today's tracked files, so a file added after the run would read as unsliced. The slice and waiver matching is the same `PathSet` code."
means = ""

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 44"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast -E 'test(/^plan_checkpoint::/) | test(/^review_runs::/) | test(/review::bounds::/)'"
result = "pass"
```

## What changed

- `tomlctl/src/review/bounds.rs`: a finished run without `stamps` that has a scope covers a commit only when the scope holds every path the commit touches, flow records aside. The two path lists come from `git show --name-only`, one of them limited by the run's `:(glob)` pathspecs. A merge commit is measured against its first parent, since a plain `git show` of a clean merge lists no path and would count as covered. A run with no scope keeps the old rule.
- The same file: a run finished as incomplete counts only when it has at least one cell, every cell is sealed and none is `uncovered`, and every scope file at the run's `head` is in a slice or waived. Any other incomplete run covers nothing and is named under `uncounted_runs`. Concerns left unselected and findings left unverified are the loose ends that do not stop it counting. An incomplete run whose `head` no longer names a commit is uncounted.
- `tomlctl/tests/review_runs.rs`: the helper that closes a run now waives everything and finishes clean, instead of passing `--incomplete`. New tests cover a scoped ranged run, each way an incomplete run fails to count and the two ways it does, and an 8-character stamp.
- `tomlctl/tests/plan_checkpoint.rs`: milestone A now has a failed gate round and a failed attempt of its own, and the raised-items test has an earlier finished checkpoint and a later abandoned one. New tests cover two launches of one milestone, a runnable next milestone beside a dropped and an empty one, and stamps and run ends that git no longer knows.

The narrow run passed 49 tests. The mutations the findings describe were not applied to the code to watch the new tests fail. The accept check, `review reproduce-status`, belongs to the gate and was not run.
