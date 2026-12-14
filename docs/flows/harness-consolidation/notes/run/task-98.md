Status: done — the twelve review test modules use the plain names, review store version 3 and the schema 8 tasks shape, and pass

```toml run-note
files_touched = [
    "tomlctl/tests/review_reproduce.rs",
    "tomlctl/tests/review_resolve.rs",
    "tomlctl/tests/review_run_show.rs",
    "tomlctl/tests/review_runs.rs",
    "tomlctl/tests/review_schedule.rs",
    "tomlctl/tests/review_settle.rs",
    "tomlctl/tests/review_stats.rs",
    "tomlctl/tests/review_store_v2.rs",
    "tomlctl/tests/review_survey.rs",
    "tomlctl/tests/review_triage.rs",
    "tomlctl/tests/review_verdict.rs",
    "tomlctl/tests/review_vocabulary.rs",
]

[[deviations]]
what = "The seeded tasks stores in review_reproduce.rs, review_runs.rs and review_schedule.rs also lose the keys schema 8 no longer reads: [policy], plan_path, last_import_refs, deps_note and acceptance"
why = "The reader silently drops unknown keys, so leaving them changes no outcome, but they are the old store shape that the outcome says these tests must no longer name"
means = "move seeded tasks stores to schema_version 8 with [[milestones]] and the milestone key"

[[deviations]]
what = "review_store_v2.rs: the write-as-version-two/one ladder test became a single refusal test covering versions 1, 2 (each names cargo xtask migrate) and 4 (names upgrade tomlctl). Each case leaves the store bytes unchanged. The three written-as tests now assert version 3"
why = "The reader takes exactly one version, so the old down-stamping case has nothing to assert; the action calls for turning the version-ladder cases into required-version cases"
means = "review_store_v2.rs's version-ladder cases become required-version cases"

[[deviations]]
what = "Shipped-catalogue and temp-catalogue directory names come from tomlctl::layout::LENS_SKILL_DIR, and the runs root from tomlctl::layout::REVIEW_RUNS_DIR. Repo-relative store strings that are compared with tool output (review_stats.rs STORE_PATH constants, review_schedule.rs REVIEW_STORE, finding-link store fields) stay as literals"
why = "These paths are not built by any tests/common helper. A literal is still the expected value in an assertion on output"
means = "point tests at the plain names through tests/common's helpers where a test builds a path"

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 98"
result = "pass"
```

## What changed

All twelve files:

- `command = "review-v2"` / `"review-plan-v2"` and `--command review-v2` / `review-plan-v2` became `review` / `review-plan`.
- Each seeded review store is now at `schema_version = 3`.
- Store paths are built with `common::scope_review_store_path`, `common::flow_review_store_path`, `common::flow_tasks_path` and `common::review_runs_dir`.
- Every temp repo that seeds flow data already came from the stamped `common::sandbox()`, so none needed a stamp added.

By file:

- `review_reproduce.rs`: the seeded flow is built on `common::tasks_store_head(&["A","B","C"])`, and its rows carry `milestone`. The written-version assertion is now 3. The finding-link store strings name `.claude/review/`.
- `review_runs.rs`: `FLOW_TASKS` is at schema 8 with `[[milestones]]` and `milestone`. Run dirs are now `.review-runs/scope-t/...`. A `runs_root()` helper replaces the literal runs root in the symlink tests. The default-builtin test uses `skills/<LENS_SKILL_DIR>`. One test name dropped `v2`.
- `review_schedule.rs`: the tasks fixture is at `common::TASKS_SCHEMA_VERSION` with `[[milestones]]`. `--checkpoint` became `--milestone` and `--settle-checkpoint` became `--settle-milestone`. Row assertions read `milestone`. One test name was renamed to match.
- `review_store_v2.rs`: covered by the version deviation above. The file name keeps `_v2`, since the task's files fix it and the accept check does not match it.
- `review_stats.rs`: the `.claude/flows/f1/plan.toml` seeds stay at `schema_version = 1`. Plan stores still read older versions (`plan/schema.rs` from_toml), and this task covers the tasks and review stores only.
- `review_triage.rs`: the `"after v2"` defer-trigger text is fixture prose, not a name, so it stays.

The task check passed: formatting (it applied rustfmt fixes to `review_store_v2.rs` and `review_triage.rs`), workspace clippy, the rg accept check, and the nextest run over all twelve modules. No check failed for code reasons, so there was nothing to report against the code under test.
