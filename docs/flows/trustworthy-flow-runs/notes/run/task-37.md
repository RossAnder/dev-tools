Status: done — input redirections, glued words, line continuations, negated filters, fix-voided reuse and report-carrying reuse fixed, with tests and doc corrections

```toml run-note
files_touched = [
  "tomlctl/src/agents/audit.rs",
  "tomlctl/src/gate/run_list.rs",
  "tomlctl/src/gate/runner/mod.rs",
  "tomlctl/src/gate/runner/python.rs",
  "tomlctl/src/gate/runner/dotnet.rs",
  "tomlctl/src/plan/gate/list.rs",
  "claude/skills/tomlctl/references/agents.md",
]

[[deviations]]
what = "The per-family negation check is a separate `selection_names_unless(words, naming, negations)` with a `Negation = (flag, fn(&str) -> bool)` slice per family, not a new field on `Naming`; `selection_names` delegates with no negations."
why = "A new `Naming` field forces edits to every `const NAMING` literal, including tomlctl/src/gate/runner/cargo.rs (a sibling's file) and js.rs (outside this task's files). The nextest filterset rule lives in the shared filterset branch in mod.rs, so cargo.rs needs no edit either."
means = "Give Naming a per-family negation check for valued name flags"

[[deviations]]
what = "`>&`/`<&` are read as one operator, so the `1` of `2>&1` is a redirect target instead of splitting the command at `&`."
why = "Needed so the descriptor after a duplication is marked as a redirect word rather than surfacing as its own simple command now that targets are kept; tree_copy and named_paths both skip it, so no reported row changes."
means = "simple_commands keeps redirect targets marked"

[[checks]]
command = "tomlctl plan task-check --slug trustworthy-flow-runs --task 37"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- agents::audit:: gate::run_list::tests::an_identical gate::runner:: plan::gate::list::"
result = "pass"
```

## What changed

- `tomlctl/src/agents/audit.rs` (F97, F115, F123 tests): `Word` now carries `redirect: Option<Redirect>` (`Read` for `<`/`<>`, `Other` for output, `<<` heredoc, `<<<` here-string and `<&`/`>&` duplication). `simple_commands` keeps targets marked; on `<`/`>` a pending all-digit word (an fd) is dropped and any other pending word is flushed as an ordinary word, so `cat f>out` keeps `f`. `named_paths` reads plain words and `Read` targets; `tree_copy` filters out every redirect word first. The unquoted `\` branch opens a word only when it keeps a character, so a backslash-newline between words makes no empty word. Tests: new `a_file_an_input_redirection_reads_is_a_named_path` (`jq . < plant.toml`, `x=$(< plant.toml)`, `cat plant.md>/dev/null` each give a Bash path row; `cat x 2>/dev/null`, output targets, heredoc/here-string delimiters and `2>&1` give none); the multi-line rsync added to the tree-copy negatives; negated/widened nextest, pytest and dotnet filters added to the not-narrowed list.
- `tomlctl/src/gate/runner/mod.rs` (F123): filterset values are judged by `filterset_names`: a `test` predicate, and outside predicate arguments no `not`/`!`, no `-` difference, and no union (`|`, `+`, `or`) beside a non-`test` predicate. Added `Negation` and `selection_names_unless`.
- `python.rs` / `dotnet.rs` (F123): pytest `-k` with a `not` token and dotnet `--filter` holding `!=`/`!~` name no test.
- `tomlctl/src/gate/run_list.rs` (F113, F124, F86): reuse is voided when an entry ended `fixed`, or when it has a fix and ended in no pass here (not credited). `same_run` compares report by format and rerun by `rerun_key`; `reused` copies the earlier report (and its `.first` aside) to the entry's own report path. New `aside_path` helper shared with `set_report_aside`. Test `an_identical_entry_after_a_fix_runs_again` covers both a fixed and a failed fix.
- `tomlctl/src/plan/gate/list.rs` (F85, F124): VSTest and MTP wrapper reruns pinned in `a_gate_entry_without_a_rerun_gets_its_runners_default`; new `a_shared_narrow_entry_with_its_own_report_runs_once_in_the_base_list` uses a pytest-runner `[[gate]]` entry so each base row gets its own report path, and asserts the shared text runs once.
- `claude/skills/tomlctl/references/agents.md` (F97, F104, F105, F123): read tool uses counted with `--read-path`; heredoc shell search over the whole logical command with the `bash -s \` example; redirection handling for the tree-copy split and the `--read-path` Bash split; negated/widened filters name no test.

The integration suite (`tomlctl/tests/gate_run_list.rs`) was not run by hand; the milestone gate runs it.
