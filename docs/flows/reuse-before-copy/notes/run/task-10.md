Status: done — the worker view shows what earlier tasks built, what finished tasks beside it own, and the recorded owners nearby

```toml run-note
files_touched = [
  "tomlctl/src/plan/view/usable.rs",
  "tomlctl/src/plan/view.rs",
  "tomlctl/src/concern_owners.rs",
  "tomlctl/src/output.rs",
  "tomlctl/tests/plan_view.rs",
  "claude/skills/tomlctl/references/plan.md",
  "claude/skills/tomlctl/references/owners.md",
]

[[deviations]]
what = "A need also prints the concerns its (owns: ...) file notes declare, and is left out of the finished-beside part."
why = "A need finished in the same milestone fits both parts. Printing it twice repeats its provides entries; leaving its concerns out would hide them."
means = "the detail's split between the first two parts"

[[deviations]]
what = "An owner that sits at the repository root is always listed, and the whole list is given when none of the task's files is in a folder."
why = "The detail gives the whole list to a repository whose sources sit at its root but no test for one. Such an owner has no folder to compare."
means = "the detail's top-level folder rule"

[[deviations]]
what = "A ninth and later need gives one line with their count."
why = "The cap would otherwise cut the list silently; the owners list already says how many it leaves out."
means = "the detail's cap of eight needs"

[[deviations]]
what = "The existing files were edited with a Python replace script, and the new tests appended with a heredoc, not with Edit and Write."
why = "A slip against the worker's file-edit rule, not a need of the task. The diff was checked afterwards: no carriage returns and no unintended removals."
means = "the Edit and Write tools"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 10"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^plan_view::/) + test(/concern_owners::tests/)'"
result = "pass"
```

## What changed

- `tomlctl/src/plan/view/usable.rs` is new. It builds the `## What you can use` section in three parts and prints nothing for a row whose executor is not `lite` or `deep`. It reads the note through `run_notes::read_note` and `run_note::parse`, then falls back to the latest stored attempt, then to the row. It folds and cuts with `one_line` and `truncate_text`.
- `tomlctl/src/plan/view.rs` calls it right after the task's own block.
- `tomlctl/src/concern_owners.rs` gains `near`: the entries `touched` leaves out whose owner shares a top-level folder with one of the files.
- `tomlctl/src/output.rs` re-exports `truncate_text` for the crate.
- `tomlctl/tests/plan_view.rs` has seven new tests, named `usable_*`, and `concern_owners.rs` has one for `near`.
- `plan.md` describes the section and `owners.md` names it among the record's readers.

A malformed owner record adds nothing to the section, since the `Owners` line above it already names the problem.

## Checks

The first task check failed two `finding_classes` tests, whose message named only `tomlctl/src/plan/schema_duplicates.rs`, a sibling's file then being written. A hand run after it did not compile for the same reason. Both passed once that file had settled: the task check with all 10 checks, the hand run with 82 tests.

Run on this flow's own task 10 with the built binary, the view was 19,293 bytes with the section in it.
