Status: done — both commit lists keep a changed store and its changed sidecar together

```toml run-note
files_touched = [
  "tomlctl/src/plan/commit_paths.rs",
  "tomlctl/tests/plan_commit_paths.rs",
  "claude/skills/tomlctl/references/plan-engine.md",
  "claude/skills/implement-engine/references/finish.md",
]

[[deviations]]
what = "after every row is stamped, `--for flow` takes back only a store and sidecar that both changed, not every path a row holds in the flow's scope"
why = "the detail would also move a held file with no sidecar, such as a note under the flow's directory, while the constraint keeps such a path in the list it is in today, after the stamp too"
means = "the detail's rule that any path of the flow's scope still changed after the stamp belongs in the flow list"

[[deviations]]
what = "the pairing works both ways: a row that holds only the sidecar also brings its changed store into `--for work`"
why = "the outcome says no list holds one of the two without the other; adding only sidecars would leave that case split"
means = "the detail's adding of the sidecar only"

[[reuse]]
need = "name a store's sidecar"
found = "tomlctl/src/integrity.rs sidecar_name"
did = "called"

[[reuse]]
need = "whether a row carries a commit stamp"
found = "tomlctl/src/tasks/schema.rs TaskRow::has_commit"
did = "called"

[[reuse]]
need = "the other file of a store and sidecar pair, from either one"
found = ""
did = "new"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 248"
result = "pass"
```

## What changed

- `tomlctl/src/plan/commit_paths.rs`: the work list adds the changed other half of each path a row owns, after `unmatched` and `untracked_by_folder` are worked out, so neither of those changes. The flow list still leaves out the work's paths, except a pair that both read changed once every row of the milestone carries a commit. The new private helper `other_half` gives the sidecar of a store and the store of a sidecar.
- `tomlctl/tests/plan_commit_paths.rs`: one new test with a milestone of two rows, one holding `.claude/owners.toml` and a flow file with no sidecar. It reads both lists before any stamp, the flow list with one row stamped, and the flow list with both stamped.
- `plan-engine.md`: the `paths` row says both rules.
- `finish.md`, step 10: the sentence that said a path the milestone commit took is never in the flow list is corrected, and the description of the work list mentions the sidecar.

## Left as it was

A file with no sidecar that a row holds under the flow's own directories, changed again after the milestone commit, is still in the work list only, so the flow-store commit does not take it. The constraint asks for that.

Any changed `<file>.sha256` counts as the sidecar of `<file>`, whether or not tomlctl wrote it.
