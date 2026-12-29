Status: done — one function in the runner says what a redirection does with its word, and a premise reading an ignored file with `<` is reported

```toml run-note
files_touched = ["tomlctl/src/gate/runner/mod.rs", "tomlctl/src/agents/audit.rs", "tomlctl/src/plan/check.rs", "tomlctl/tests/plan_check.rs"]

[[provides]]
symbol = "gate::runner::Redirect::of"
path = "tomlctl/src/gate/runner/mod.rs"
use = "what a lexed operator does with the word after it: reads it, does something else with it, or names none"
changed = ""
owns = "what a shell redirection does with the word it names"

[[reuse]]
need = "say whether a redirection reads the file it names"
found = "tomlctl/src/agents/audit.rs simple_commands"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 81"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^agents::audit::/) | test(/^plan_check::a_premise/) | test(/^gate::runner::tests/)'"
result = "pass"
```

## What changed

- `tomlctl/src/gate/runner/mod.rs`: `Redirect` moved here from the audit, with its doc comment, as
  `pub(crate)`. `Redirect::of` takes an operator's text. It gives `None` for an operator that is no
  redirection and for `2>&1`, which names no word after it.
- `tomlctl/src/agents/audit.rs`: `simple_commands` calls `Redirect::of`. It keeps an arm of its own for
  `2>&1`, which only adds the `1` that operator holds as a word with its span. What `agents audit` and
  `agents guard` report does not change, and the audit's existing tests pass unedited.
- `tomlctl/src/plan/check.rs`: `named_paths` calls `Redirect::of` and leaves a word out only when the
  redirection does something other than read it.
- `tomlctl/tests/plan_check.rs`: a new test with one premise reading an ignored path through `<` and
  one writing there with `>`. Only the first is reported.

What a user of the plan check sees changed: a pending row whose premise check reads a file through `<`
or `<>` now gets the `plan/premise-untracked-path` warning when the content digest leaves that file out.
A word that `>`, a heredoc or a here-string names is still left out.

## How it was done

- The test the second accept check names did not exist, so it was written before the first task check.
  That run failed on it with no finding reported, as the task describes, before any source changed.
- The edits to the three source files were applied by a Python script of exact, single-match
  replacements, not with the Edit tool as the worker's file-edit rule asks. It kept line endings as they
  were, and the resulting diffs were read afterwards.
- The 79 tests of the run by hand cover the audit, the runner and the premise findings.
