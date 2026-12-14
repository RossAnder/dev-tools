Status: done — all ten plan test modules use the plain names and the new store shapes, and pass now that a new tasks store is seeded at its required version

```toml run-note
files_touched = [
    "tomlctl/tests/plan_approve.rs",
    "tomlctl/tests/plan_check.rs",
    "tomlctl/tests/plan_close.rs",
    "tomlctl/tests/plan_commit_paths.rs",
    "tomlctl/tests/plan_drift.rs",
    "tomlctl/tests/plan_emit.rs",
    "tomlctl/tests/plan_lifecycle.rs",
    "tomlctl/tests/plan_milestone.rs",
    "tomlctl/tests/plan_next.rs",
    "tomlctl/tests/plan_open.rs",
]

[[deviations]]
what = "plan_milestone.rs: every graded stamp assertion (3, 4, 5, 6, 7, and the 'goes back to 2' cases) now expects TASKS_SCHEMA_VERSION, and each `starts_with(\"schema_version = N\")` check now matches the one version line. The test base_overlay_and_cleanup_are_stored_and_stamp_version_7 is renamed ..._at_the_one_version"
why = "The tasks store now has exactly one version (tasks/schema.rs SCHEMA_VERSION = 8), so the graded stamps no longer exist. Each test still asserts the same stored values and the same byte round-trips"
means = "move seeded tasks stores to schema_version 8"

[[deviations]]
what = "plan_milestone.rs update_external_gate_replaces_the_gates_and_the_marks_together: after --clear-gate, the test now expects no `gates` key (None) where it expected Some([])"
why = "The new writer omits empty execution facts. tasks/schema.rs module doc: 'a row recording no execution fact is written as its id and rationale alone'. The assertion still checks that --clear-gate leaves no gate"
means = ""

[[deviations]]
what = "plan_check.rs a_milestone_with_no_gate_only_warns: the third case removed the [[milestones]] spec while [[checkpoints]] still declared A. It now writes a [[milestones]] row with only id and rationale"
why = "Once the two tables are merged, removing the row removes the declaration, which raises milestone/orphan-task. A bare row is the new shape's way to say a declared milestone has no gate record"
means = "rename checkpoint keys to milestone"

[[deviations]]
what = "plan_emit.rs: store() now goes through a new store_in(milestones, ...). store_in merges each extra `milestones` entry into the declared entry with the same id, or appends it when no entry has that id. The four-milestone schedule test passes its A..D list to store_in"
why = "The old fixtures declared ids under [[checkpoints]] and layered milestone specs on top. Merging by id reproduces the shape the migration writes. A plain extend would have dropped milestone N or the rationales"
means = "move seeded tasks stores to [[milestones]]"

[[deviations]]
what = "plan_emit.rs lane_fixture_rows now stages .claude/layout.toml together with .gitignore before its commit"
why = "The stamped sandbox leaves the stamp untracked, so lane-check listed it as out of lane in ten lane tests"
means = "stamp every temp repo that seeds flow data"

[[deviations]]
what = "Unstamped temp roots in plan_check.rs (Flow::seeded), plan_next.rs (Flow::new) and plan_open.rs (root()) now call common::stamp_layout. They do not switch to common::sandbox"
why = "sandbox also copies a git template and a .gitignore, which these fixtures never had. Adding only the stamp changes nothing else they observe"
means = "stamp every temp repo that seeds flow data"

[[deviations]]
what = "Relative store and run-dir strings that are stored values or compared with output stay literal under the plain names (.claude/review/fixture.toml, .review-runs/..., .implement-runs/...). Flow-relative review-store names come from tomlctl::layout::REVIEW_STORE_FILE, and catalogue dirs from LENS_SKILL_DIR. plan_milestone's seed_v2 helper is renamed seed_flow"
why = "The tests/common path helpers return absolute PathBufs, which would change what these assertions compare"
means = "through tests/common's helpers where a test builds a path"

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 99"
result = "pass"
```

## What changed

This run is a restart. The earlier attempt left every edit in place and failed only on
`plan_lifecycle::a_plan_runs_from_open_to_drift`, because `plan open` seeded the tasks store at
schema_version 1. Task 108 has since fixed that seed in `tomlctl/src/io.rs`. This run changed no test
file. It reran the task check, and all 13 checks passed: the ten format checks, workspace clippy,
the rg accept check, and the nextest run over the ten modules, `plan_lifecycle` included.

What the earlier attempt changed, all still in place:

- **Tasks stores** are at schema_version 8. `plan_path`, `last_import_refs`, `[policy]`, `deps_note`
  and `acceptance` are gone. Each `[[checkpoints]]` row is merged into `[[milestones]]` with its
  `rationale`, and rows carry `milestone`. The flag is now `tasks add --milestone`, the add-many key
  is `milestone`, and the audit change field is `milestone`.
- **Review stores** are at schema_version 3, with `command = "review-plan"` and `--command review-plan`.
  Store paths are `.claude/review/` or `REVIEW_STORE_FILE`.
- **Run dirs** are `.review-runs/` and `.implement-runs/`.
- **Workflow and command names**: `plan-investigate` replaces the old investigate Workflow name, and
  the plan-review blocker now reads `the /plan Review step`.
- **Test names**: tests that named checkpoint now name milestone. In plan_check these are
  `an_after_naming_no_milestone_is_an_error` and `a_milestone_scope_naming_no_milestone_is_refused`,
  whose stderr check now matches `names no milestone`. plan_milestone has two more.
- **Stamps**: every temp repo that seeds flow data carries `.claude/layout.toml`.
  `plan_open.rs` needed only that stamp.
