Status: done — each runner adapter now says whether a selection names tests, and the heredoc reader finds a shell named earlier in the logical command

```toml run-note
files_touched = [
  "tomlctl/src/agents/audit.rs",
  "tomlctl/src/gate/runner/mod.rs",
  "tomlctl/src/gate/runner/cargo.rs",
  "tomlctl/src/gate/runner/python.rs",
  "tomlctl/src/gate/runner/dotnet.rs",
  "tomlctl/src/gate/runner/js.rs",
]

[[deviations]]
what = "The Adapter method is names_tests(&self, recognised: &Recognised, wrapped: bool), not names_tests(words)"
why = "The libtest --lib rule and the pytest .py-path rule were runner-specific too (audit.rs selects_tests); taking the Recognised lets each adapter own them, so audit.rs no longer matches on runner ids at all. A words-only signature would have left those two rules in audit.rs."
means = "give the Adapter trait a names_tests(words) method"

[[deviations]]
what = "The shared word walk lives once in runner/mod.rs (selection_names over a per-family Naming of not-naming flags, filtersets and an excluding prefix); each family declares its own Naming const beside its adapter"
why = "The walk is identical across families; only the flag lists differ. Duplicating the loop four times was the alternative, rejected as four copies to keep in step."
means = "each family's flags beside its adapter"

[[checks]]
command = "tomlctl plan task-check --slug trustworthy-flow-runs --task 15"
result = "pass"
```

## What changed

- `tomlctl/src/gate/runner/mod.rs`: the `Adapter` trait gains a required `names_tests(recognised, wrapped)`; a public `runner::names_tests` checks tier suite and dispatches to the runner's adapter. A `Naming` struct and `selection_names` hold the word walk the old audit `names_tests` did (the attached `-E` form is honoured only where `-E` is among the family's filtersets), plus `selection_words`.
- `cargo.rs`: `NAMING` (target and test-set flags and `--skip` name none; `-E`, `--filterset`, `--filter-expr` are filtersets); a libtest run still needs `--lib` unless wrapped.
- `python.rs`: `NAMING` (`-m`, `--deselect`, `--ignore`, `--ignore-glob`); a `.py` path still counts as naming a test.
- `js.rs`: `NAMING` (`--shard`, `--exclude`, `--testPathIgnorePatterns`, `--changedSince`, `--selectProjects`).
- `dotnet.rs`: `NAMING` with the `--filter-not-` excluding prefix.
- `tomlctl/src/agents/audit.rs`: `NOT_NAMING_VALUED`, `FILTERSETS`, `selects_tests` and `names_tests` removed; `narrowed_test` calls `runner::names_tests`. `without_heredoc_bodies` now judges the shell over the logical command an opening line ends: lines joined by a trailing backslash, and, when the line closes a `{ }` or `( )` group, every non-body line from the group's opener (`group_marks` finds `{`/`}` words and words starting `(`/`)`, not `((`/`))`). A heredoc opened on an inner line of a group is still judged by its own continuation chain only, so a file heredoc beside an earlier `bash` line keeps being dropped. New unit test `a_heredoc_shell_named_on_an_earlier_line_is_read` covers both forms from the item and the negative cases.

Flag lists were split so each family keeps only the flags that can appear in its own selection words; cargo's `--exclude` was dropped from its list because cargo's parser files it under scope, never under the selection. Every existing audit case was checked against the split lists by reading the parsers; the gate runs the audit and run-report suites.
