Status: done — the survey pins git's option and patch parsing, pairs type changes, and starts windows on the first-parent line

```toml run-note
files_touched = ["tomlctl/src/review/survey.rs", "tomlctl/tests/review_survey.rs", "claude/skills/review-lenses/SKILL.md"]

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 32"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast -E 'test(/^review_survey::/)'"
result = "pass"
```

## What changed

`tomlctl/src/review/survey.rs`

- F57: `Repo::load_diff` passes `--end-of-options` directly before the range in both `git diff` calls, and `Repo::changed_bytes` passes it before `{head}:{path}` in `git show`.
- F66: a new constant, `PATCH_FORMAT`, holds the three flags both patch readers already passed plus `--src-prefix=a/`, `--dst-prefix=b/` and `--submodule=short`. `load_diff` and `count_in_window` both use it.
- F67: `load_diff` expects two patch sections for a `T` entry and joins them into that entry's patch. The section count is compared with that expected total, and the doc comment says so.
- F76: `stack_lines` passes `--first-parent` to `git rev-list`, and its doc comment says why.

`claude/skills/review-lenses/SKILL.md`

- F76: the `test_lines` bullet says "the newest first-parent commit older than the window".

`tomlctl/tests/review_survey.rs`

- Six new tests:
  - F57: `a_stored_range_never_reaches_git_as_an_option`
  - F66: `user_diff_config_does_not_change_the_signals`
  - F67: `a_file_replaced_by_a_symlink_keeps_the_diff_signals` (Unix only)
  - F73: `a_test_lines_signal_is_raised_by_its_count_alone`
  - F74: `test_lines_of_every_file_root_at_the_directories_whose_tests_grew`
  - F76: `test_lines_in_a_window_start_from_the_first_parent_line`
- A `days_ago` helper replaces the epoch arithmetic three existing tests each repeated.

## Evidence

The six tests were written first and run against the unfixed code. The four defect tests (F57, F66, F67, F76) failed there. F73 and F74 only add coverage, so they passed there too. All 32 `review_survey` tests pass after the fix. The mutations F73 and F74 describe were not run.

The F66 test sets `diff.noprefix` and `diff.submodule` together. On the unfixed code it stopped at its first assertion, the submodule one, so the `diff.noprefix` half was not separately seen failing.

## Security

A crafted `base` or `head` in a stored run can no longer be read by git as an option by the survey's `git diff` and `git show` calls: the range fails as a revision and the diff signals are recorded unknown. The test checks that the file outside the repo keeps its bytes; it exercises the `git diff` calls. The `git show` argument is guarded the same way but has no test of its own, since a range that fails in `git diff` never reaches it. `tomlctl/src/review/runs.rs` also hands a base and a range to git at `review run start`; with `--base` and `--head` given they are first resolved by `resolve_rev`, which passes `--end-of-options`. The bounds computed by `--flow-bounds` were not traced.
