Status: done — stamping a done row's commit records each owner its file notes declare, and the flow-store commit lists the owner store

```toml run-note
files_touched = [
  "tomlctl/src/tasks/update.rs",
  "tomlctl/src/tasks/dispatch.rs",
  "tomlctl/src/tasks/schema.rs",
  "tomlctl/src/plan/commit_paths.rs",
  "tomlctl/tests/tasks_write.rs",
  "tomlctl/tests/plan_commit_paths.rs",
  "claude/skills/tomlctl/references/tasks-write.md",
  "claude/skills/tomlctl/references/tasks-store.md",
  "claude/skills/tomlctl/references/plan-engine.md",
]

[[deviations]]
what = "`owners` and `owner_errors` are printed, both together, only when a stamped row declares an owner, rather than on every update"
why = "a row with no owns note must be stamped exactly as before, and the update envelope already adds its optional keys only when they apply. The alternative, always printing two empty lists as `review reconcile` does, is uniform but changes every update's output"
means = ""

[[deviations]]
what = "The owns form is read only when it opens the note or follows one leading parenthetical, and its concern runs to the matching `)`"
why = "matching it anywhere would record an owner from a note that only mentions the form; stopping at the first `)` would cut a concern that holds a parenthesis"
means = ""

[[tangential]]
kind = "debt"
area = "tomlctl/src/concern_owners.rs"
summary = "`tasks update` and `review reconcile` each map `Appended.replaced` to `added` or `replaced` and each loop append into owners and owner_errors rows"
why = "two copies of one report shape can drift"
proposal = "put the action word, and perhaps the append-and-report loop, on the owner module and call it from both"

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 25"
result = "pass"
```

## What changed

- `tomlctl/src/tasks/schema.rs`: `FileNote::owned_concern` reads the `(owns: <concern>)` form.
  `FileKind::of_note` is unchanged; a unit test holds that it reads such notes as it did.
- `tomlctl/src/tasks/update.rs`: each outcome carries what its row owns when the patch set a commit
  and the row is done as the write leaves it. `record_owners` appends those entries after the store
  write. Stamping the same commit again appends again, so it replaces the entry, and it also retries
  one refused earlier.
- `tomlctl/src/tasks/dispatch.rs`: calls it for a `--slug` target that is not a dry run, and adds the
  two keys.
- `tomlctl/src/plan/commit_paths.rs`: header only. The flow's exempt stores in `plan/claims.rs`
  already held the owner store and its sidecar, so the listing needed no code; a new test covers it
  untracked, unchanged and differing from `HEAD`.
- The three references document the note form, the two keys and the two paths.

A concern left blank, as in `(owns: )`, is refused by the owner record and shows in `owner_errors`.
A form with no closing parenthesis is not read as one, and nothing reports it.

The first task check could not compile because of an in-flight edit in
`tomlctl/src/review/catalogue.rs`, held by another task; the second passed all ten checks, the
`owner_note` tests among them. The full `tasks_write` and `plan_commit_paths` files were not run
here and are left to the milestone gate.
