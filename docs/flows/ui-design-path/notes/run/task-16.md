Status: done — `tomlctl plan run look` records the user's answer on each finished surface as a `[[look]]` row, and a run note may list `new_patterns`

```toml run-note
files_touched = [
  "tomlctl/src/plan/schema.rs",
  "tomlctl/src/plan/schema_look.rs",
  "tomlctl/src/plan/run_look.rs",
  "tomlctl/src/plan/run_note.rs",
  "tomlctl/src/plan/run_notes.rs",
  "tomlctl/src/plan/mod.rs",
  "tomlctl/src/plan/dispatch.rs",
  "tomlctl/src/cli/types/plan.rs",
  "tomlctl/src/cli/types/mod.rs",
  "tomlctl/README.md",
  "tomlctl/tests/plan_run_records.rs",
  "tomlctl/tests/output_options.rs",
  "tomlctl/tests/capabilities.rs",
  "claude/skills/tomlctl/references/plan-run.md",
  "claude/skills/tomlctl/references/plan-store.md",
]

[[deviations]]
what = "a surface given without `departures` or `new_patterns` takes them from the newest attempt of each row that builds it; a list given, `[]` included, is stored as given"
why = "the design says both come from the builder's run note but not who copies them; requiring them in the payload would lose a pattern the caller forgot, and never taking them would leave no way to drop a deviation that is not about the design"

[[deviations]]
what = "`blockers` is required on every surface, `[]` meaning none"
why = "nothing in the plan store says what blocks, so a payload that left the key out would land a blocked surface unnoticed"

[[deviations]]
what = "a look is refused when it leaves out a surface whose newest answer is not `land` or `keep-old`"
why = "the newest row decides the commit, so a surface nobody answered for could be committed; asking for every surface each time was the alternative, and it would make the look after a `keep-old` read `change` again"

[[deviations]]
what = "the row's `answer` is checked against its surfaces and refused when they disagree"
why = "the detail has the payload carry it and the design derives it; the check keeps both true"

[[deviations]]
what = "an attempt with `new_patterns` and no look in the store raises no version stamp"
why = "the constraint fixes the version of a store holding no look; an older binary would drop the key at its next write, and `plan run notes` reads it from the note again while that run is the milestone's latest"

[[deviations]]
what = "`tomlctl/src/plan/store.rs` was not edited"
why = "it takes the version and the conversions from schema.rs, so nothing in it depends on the new array"

[[tangential]]
kind = "debt"
area = "claude/skills/tomlctl/SKILL.md"
summary = "the index entry of references/plan-run.md lists four leaves and leaves out `plan run look`"
why = "a reader choosing a reference by that line does not find where the verb is described"
proposal = "add `plan run look` to that entry; later rows of this milestone hold the file"

[[tangential]]
kind = "debt"
area = "tomlctl/src/plan"
summary = "run_visual.rs, request.rs and run_look.rs each hold private helpers that read a JSON payload: known keys, a text, a list"
why = "their refusals drift in wording, and a fourth payload verb would copy them again"
proposal = "one small module of payload readers that the three call"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 16"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast -E 'test(/^plan::schema/) + test(/^plan::run_note/) + test(/^output_options::/) + test(/^capabilities::/) + test(/^plan_run_records::(look|an_acc|a_second|a_state|a_store)/)'"
result = "pass"
```

## What changed

- `schema_look.rs` holds the `[[look]]` row, its two answer vocabularies and its reading and writing. `schema.rs` keeps the rows in `PlanStore` and stamps a store holding one `11`; every other store keeps the stamp it had. The attempt row gains `new_patterns`, written only when set.
- `run_look.rs` is the verb. It appends one row per call and refuses: `land` with a blocker standing and no `backlog`, a surface the milestone lacks, `keep-old` for a surface that replaces nothing, and a milestone with `ui_states`, naming `plan run visual`. The other refusals are the deviations above.
- `run_note.rs` reads `new_patterns` as a list of strings, and `run_notes.rs` copies it to the attempt.
- The capability `plan_run_look`, the README row, the two reference files and the tests follow.

## For the rows that read this

- Every call appends a row, so a call repeated by mistake counts as another look, and a repeated `change` raises the `n` of `change-<n>`.
- The row of a second look may hold only the surfaces that were still open.
- `plan run notes` has to run before `plan run look`, or the builder's departures and patterns are not there to take.

The task check failed once on this task's own files, a test fixture without the new field, and passed after the fix. The hand-run selection ran 185 tests and all passed. The compiler warned of an unused import in `tomlctl/src/capture/compare.rs`, which this task does not hold.
