Status: done — the review verbs that write replay through one function, word a refused batch one way, and count a prose edit's matches by one rule

```toml run-note
files_touched = [
  "tomlctl/src/review/add.rs",
  "tomlctl/src/review/apply.rs",
  "tomlctl/src/review/escalation.rs",
  "tomlctl/src/review/reconcile.rs",
  "tomlctl/src/review/reproduce.rs",
  "tomlctl/src/review/schedule.rs",
  "tomlctl/src/review/settle.rs",
  "tomlctl/src/review/triage.rs",
  "tomlctl/src/review/verdict.rs",
]

[[deviations]]
what = "`triage.rs::stored_picks` is deleted, not moved onto the list reader"
why = "`review triage --picks` now goes through `store::replay`, which compares whole stores, so nothing reads the stored picks"
means = "read `stored_picks` with the borrowed list form in review/store.rs"

[[deviations]]
what = "`review schedule` still builds its task-store read flags by hand"
why = "that read lets tasks.toml be missing, and `store::read_args` is the strict read"
means = "build every read flag with `store::read_args`"

[[provides]]
symbol = "review::apply::is_prose"
path = "tomlctl/src/review/apply.rs"
use = "whether a record target is brief or design prose, edited by replacing text that occurs once"
changed = ""

[[reuse]]
need = "whether a record target is prose"
found = "tomlctl/src/review/apply.rs is_prose"
did = "extended"

[[reuse]]
need = "count where a text occurs"
found = "tomlctl/src/review/add.rs occurrences"
did = "called"

[[reuse]]
need = "write only when a call changes the store, and the strict read flags"
found = "tomlctl/src/review/store.rs replay, read_args"
did = "called"

[[reuse]]
need = "refuse a batch or id set that landed nothing"
found = "tomlctl/src/review/mod.rs refused_rows, refused_batch"
did = "called"

[[reuse]]
need = "a finding's list field"
found = "tomlctl/src/review/store.rs Finding::list"
did = "called"

[[reuse]]
need = "whether a task row is committed"
found = "tomlctl/src/tasks/schema.rs TaskRow::is_committed"
did = "called"

[[reuse]]
need = "strip a leading byte-order mark"
found = "tomlctl/src/io.rs strip_bom"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 80"
result = "pass"
```

## What changed

**Prose matches.** `review add` asks `apply::is_prose`, and `apply.rs::place` finds `expect` and `new`
with `add::occurrences`. What users of `review apply` see: an `expect` that matches twice by overlap,
such as `aXa` in `aXaXa`, is refused as ambiguous, where the first match used to be edited. The same
count decides whether an edit is already made. So an interrupted edit whose `new` creates an
overlapping second `expect` partly outside itself is refused as ambiguous on a re-run, not recovered.

**Replays.** `verdict`, `reproduce`, `triage` (its dispositions and `--picks`), `settle` and
`reconcile` go through `store::replay`, their refusals inside the closure. `reconcile` used to decide
by its report: every resolved, reopened or retitled entry changes the finding, and nothing else does,
so comparing stores gives the same answer, and `Report::moved` is gone. It reads both stores with one
strict read, having already refused a missing `tasks.toml`.

**Refused batches.** `verdict --ndjson` and `reproduce` use `refused_batch`; `apply`, `schedule`,
`triage` and a single verdict take ids and not a batch, so they use `refused_rows` with no argument
named. The words are unchanged. `review reproduce` with every row refused now reports `arg` as
`ndjson`. Its refusal of an empty batch is unchanged and still names no argument.

**Lists and the rest.** `schedule`, `reconcile` and `triage` read stored lists with `Finding::list`;
`reconcile` calls `is_committed`; `escalation` strips one byte-order mark with `strip_bom`, where it
stripped any number.

`mod.rs`, `store.rs` and `recheck.rs` needed no edit: the earlier work on the store helpers had
already moved them, and the helpers fitted as they stood.

## Left alone

`review/survey.rs` still builds its own read flags and finds its run by hand; another task holds it.

## Checks

The two new tests, `apply_and_add_count_overlapping_matches_alike` and
`a_reproduce_batch_that_lands_nothing_names_its_argument`, passed in the task check. Its workspace
lint was `noise`: `glimpse/src/view/inbox.rs` and `glimpse/src/transcript.rs` did not compile, and
`tomlctl/src/review/survey.rs` drew one clippy warning, all in files this task does not hold. The
`tomlctl` library itself compiled with no diagnostic in this task's files. The existing integration
tests of these verbs under `tomlctl/tests/`, and the milestone's reproduce check, were not run here;
the gate runs them.
