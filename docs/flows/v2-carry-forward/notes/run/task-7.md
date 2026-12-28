Status: done — `plan duplicates` prints the size of each milestone's change, read from its stamped commits

```toml run-note
files_touched = [
  "tomlctl/src/plan/change_size.rs",
  "tomlctl/src/plan/mod.rs",
  "tomlctl/src/plan/duplicates.rs",
  "tomlctl/tests/plan_duplicates.rs",
  "claude/skills/tomlctl/references/plan-duplicates.md",
]

[[deviations]]
what = "A renamed file counts as neither new nor deleted, and a file one of the milestone's commits adds and another deletes counts as neither"
why = "The detail does not say; counted per commit, a move would show as growth. The alternative, `--no-renames`, is simpler to parse but adds a moved file's whole length to the added lines and skews the test share"
means = ""

[[deviations]]
what = "The text line names deleted files only when there are some, says `no new files` for none, and leaves the test share out when no line was added"
why = "The detail gives one example line; this follows how the same output already treats `left` and `no fixes`"
means = ""

[[provides]]
symbol = "plan::change_size::ChangeSize"
path = "tomlctl/src/plan/change_size.rs"
use = "how large the change of a set of commit stamps is: lines, new and deleted files, test share, as JSON or one line"
changed = ""

[[provides]]
symbol = "plan::change_size::percent"
path = "tomlctl/src/plan/change_size.rs"
use = "a part as a rounded whole percentage of a whole, none when there is no whole"
changed = ""

[[reuse]]
need = "run git without failing the command"
found = "tomlctl/src/git_stdin.rs git_quiet"
did = "called"

[[reuse]]
need = "tell two spellings of one commit apart from two commits"
found = "tomlctl/src/git_stdin.rs commit_of"
did = "called"

[[reuse]]
need = "the commit stamps of a milestone's rows"
found = "tomlctl/src/plan/checkpoint.rs stamps_of"
did = "called"

[[reuse]]
need = "print the size among a milestone's figures"
found = "tomlctl/src/plan/duplicates.rs figures"
did = "extended"

[[reuse]]
need = "a rounded percentage"
found = "tomlctl/src/plan/duplicates.rs figures, written inline"
did = "extended"

[[reuse]]
need = "read git's --numstat output"
found = "tomlctl/src/review/runs.rs changed_lines"
did = "new"

[[reuse]]
need = "a number with thousands separators"
found = ""
did = "new"

[[tangential]]
kind = "debt"
area = "tomlctl/src/cli/types/plan.rs"
summary = "The help text of `plan duplicates` does not say that it also prints the size of each milestone's change"
why = "A reader of `--help` does not learn of the figure"
proposal = "Add it to the doc comment of the `Duplicates` variant of the plan command"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 7"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^plan_duplicates::(figures|a_fix)/) | test(/plan::change_size::/)'"
result = "pass"
```

## What changed

- `tomlctl/src/plan/change_size.rs` (new): resolves the stamps to distinct commits and reads each with
  `git show --numstat` and `git show --name-status --diff-filter=AD`. Any stamp git cannot read makes the
  whole size absent, never a partial figure.
- `tomlctl/src/plan/duplicates.rs`: each milestone's figures carry the size, as a last line in the text
  form and as `size` in the digest, `null` when absent. The time share uses the shared `percent`.
- `tomlctl/src/plan/mod.rs`: declares the module.
- `tomlctl/tests/plan_duplicates.rs`: two new tests, one over two commits with a rename, a deletion, a
  binary file and a file added then removed, one over an unreadable stamp. The two tests that spell out a
  milestone's figures now include the size.
- `claude/skills/tomlctl/references/plan-duplicates.md`: the new line and key, with what counts as a test.

`changed_lines` in `tomlctl/src/review/runs.rs` also reads `--numstat`, but gives one total of added plus
removed lines over a range and needs no paths, so only the git flag is shared. It was left alone.

The test mark is a plain substring, as specified, so a path such as `src/inspector.rs` counts as a test.

Run from the crate's last build against the finished flow `reuse-before-copy`, it printed a size for the
milestones looked at, such as `+3,708 lines net, 9 new files, 33% of the added lines are tests` for A.
