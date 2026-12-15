Status: done — a failed command runs whole in the narrow list once one of its failed tests' names is gone from the tree

```toml run-note
files_touched = [
  "tomlctl/src/plan/gate/list.rs",
  "tomlctl/tests/plan_emit.rs",
  "claude/skills/tomlctl/references/plan-engine.md",
  "tomlctl/tests/plan_run_records.rs",
]

[[deviations]]
what = "The search leaves out `.claude/` and `docs/flows/`, though the outcome says no file of the working tree"
why = "The flow's own plan store records every failed id, so the old name would always be found and the rule would never apply. `tomlctl sweep` leaves out the same two folders for the same reason. A test living under either runs whole, the safe side."

[[deviations]]
what = "A name counts as present only as a whole word, not as part of a longer one"
why = "Renaming `foo` to `foo_bar` is a common rename, and a substring search would still find `foo`"

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 73"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast -E 'test(/^plan_emit::(run_dir_|narrow_)/) | (test(/^plan_run_records::/) & test(/narrow|waiver|skip/)) | test(/^gate_replay::(base|tier)_/) | test(/^plan::gate::/) | test(/^plan_next::.*narrow/)'"
result = "pass"
```

## What changed

- `tomlctl/src/plan/gate/list.rs`: `narrow_unfiltered` takes a `Reruns` mode. The narrow list asks for
  `Runnable`, which gives a command whole when a failed id's test name is gone. `stands_for` asks for
  `Filled`, which never looks at the tree, so a filled rerun recorded before a rename still maps back and
  a command recorded whole maps to itself. One `git grep` looks for all the names of a run, read from
  stdin, in tracked and unignored files. When git cannot search, the filled rerun stays.
- The name judged is the id's last segment less a closing parameter list. Sentence-style titles, file
  paths (vitest and jest ids) and anything else that is not a plain ASCII identifier keep the filled rerun.
- `tomlctl/tests/plan_emit.rs`: four new `narrow_` tests, and the gate-run fixture now writes a file
  holding the names its ids use. No existing assertion changed.
- `claude/skills/tomlctl/references/plan-engine.md`: the rule under Narrow lists; the file stays at 600 lines.
- `tomlctl/tests/plan_run_records.rs`: one fixture line in `narrow_flow_shaped`, a file holding `fn b() {}`.
  Eleven tests there failed without it, because `plan run gate --narrow` holds a record to the same list.
  The file was outside this task; request Q8 asked for it and was granted.

## Worth knowing

A test whose name a macro generates, such as a `case_1`, appears in no source file, so its command always
runs whole in a fix round. That costs time, not proof.

The `git grep` flags were checked against git 2.56.1 in a scratch repository, with `color.grep`,
`grep.lineNumber` and `submodule.recurse` set against them: exit 1 for no match, 128 outside a work tree.
