Status: done — plan check warns `plan/ui-describe-missing` for an undescribed state or control; ui-layout names `--ui-describe` on `milestone add` and its merge behaviour

```toml run-note
files_touched = ["tomlctl/src/plan/check.rs", "claude/skills/tomlctl/references/plan.md", "claude/skills/plan-engine/references/ui-layout.md"]

[[deviations]]
what = "Added a local helper `milestone_committed` in check.rs (rows present, all done with a commit) rather than reusing an existing one"
why = "The equivalent test lives inline in plan/milestone.rs (refuse --before) and tasks/milestones.rs status labels; neither is a reusable function in a file this task holds"
means = ""

[[deviations]]
what = "ui-layout.md's added sentence also names `plan/ui-describe-missing` beside `plan/ui-describe-unknown`"
why = "The new class is the check for the gap the paragraph asks the author to avoid; one clause, same sentence the finding specified"
means = ""

[[checks]]
command = "tomlctl plan task-check --slug trustworthy-flow-runs --task 40"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- plan::check::tests::a_state_or_control plan::check::tests::a_description_of"
result = "pass"
```

## What changed

- `tomlctl/src/plan/check.rs`: new `ui_describe_missing_findings`, wired into `check` after `ui_describe_findings`. Per milestone not finished by drop, not committed (has rows, all done and stamped) and with non-empty `ui_states`, it emits one warning of class `plan/ui-describe-missing` naming each state and control lacking a `ui_describe` entry. Unit test `a_state_or_control_with_no_description_is_reported_until_committed` covers the gap, a committed milestone being silent, and a fully described one being silent.
- `claude/skills/tomlctl/references/plan.md`: class-table row for `plan/ui-describe-missing` after `plan/ui-describe-unknown`.
- `claude/skills/plan-engine/references/ui-layout.md`: `plan milestone add` now listed as taking `--ui-describe`; added that `--ui-describe` replaces only the descriptions it names (verified: plan/milestone.rs:1174-1179 merges into the stored map), with the two warning classes it can draw.

The task check's formatter applied a fix to check.rs (outcome `fixed`).
