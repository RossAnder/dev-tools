Status: done — the review store finds a run, reads the write flags and replays an edit in one place, and an unknown run is `not_found` from every verb here

```toml run-note
files_touched = [
  "tomlctl/src/review/add.rs",
  "tomlctl/src/review/bounds.rs",
  "tomlctl/src/review/cells/append.rs",
  "tomlctl/src/review/cells/mod.rs",
  "tomlctl/src/review/cells/propose.rs",
  "tomlctl/src/review/cover.rs",
  "tomlctl/src/review/digest.rs",
  "tomlctl/src/review/escalation.rs",
  "tomlctl/src/review/mod.rs",
  "tomlctl/src/review/query.rs",
  "tomlctl/src/review/recheck.rs",
  "tomlctl/src/review/resolve.rs",
  "tomlctl/src/review/run_show.rs",
  "tomlctl/src/review/runs.rs",
  "tomlctl/src/review/stats.rs",
  "tomlctl/src/review/store.rs",
]

[[deviations]]
what = "`review escalation fix` keeps its own refusal of a finished run instead of calling `store::refuse_finished`"
why = "its message also names the escalation and why the finding could not be verified there, which the shared one would lose"
means = "one check that refuses a finished run, called from every verb of this task"

[[deviations]]
what = "`cells::coverage_accounting` takes the run in place of its id"
why = "every caller has already found the run, so its own lookup, which had no store path to report, went away"
means = "call `store::find_run` wherever the lookup is spelled out"

[[deviations]]
what = "`review add` and `review escalation record` already use the refused-row helpers"
why = "both copies are in files this task holds; the words they print are unchanged"
means = "call the batch helper from `review plan` only, the other verbs later"

[[provides]]
symbol = "review::store::find_run, find_run_mut"
path = "tomlctl/src/review/store.rs"
use = "find a run by id in a loaded store or under the lock, given the store path and the verb"
changed = "an unknown run is `not_found` with the store's path; add, cover, escalation record and fix, plan, resolve, run update and run finish gave `validation` with no path"

[[provides]]
symbol = "review::store::refuse_finished"
path = "tomlctl/src/review/store.rs"
use = "refuse a write on a finished run"
changed = ""

[[provides]]
symbol = "review::store::read_args"
path = "tomlctl/src/review/store.rs"
use = "the strict read flags of a write verb, from its write flags"
changed = ""

[[provides]]
symbol = "review::store::replay"
path = "tomlctl/src/review/store.rs"
use = "run an edit on a copy of the loaded store, and under the lock only when it changed something; returns the edit's result and whether nothing changed"
changed = ""

[[provides]]
symbol = "review::store::strings_of, Finding::list"
path = "tomlctl/src/review/store.rs"
use = "the strings of a stored row's or a finding's list field, borrowed"
changed = ""

[[provides]]
symbol = "review::refused_rows, review::refused_batch"
path = "tomlctl/src/review/mod.rs"
use = "a head and the refused rows one per line, as text, or as the refusal of an --ndjson batch"
changed = ""

[[provides]]
symbol = "review::add::strings"
path = "tomlctl/src/review/add.rs"
use = "the strings of a JSON row's list, beside `str_of`"
changed = ""

[[reuse]]
need = "find a run by id"
found = "tomlctl/src/review/cells/mod.rs find_run"
did = "extended"

[[reuse]]
need = "a finding's or run's list field"
found = "tomlctl/src/review/store.rs texts"
did = "extended"

[[reuse]]
need = "the rule that a replay writes nothing"
found = "tomlctl/src/review/resolve.rs run"
did = "extended"

[[reuse]]
need = "refuse a batch that landed nothing"
found = "tomlctl/src/items/ndjson.rs batch_err"
did = "called"

[[reuse]]
need = "a string or a line number off a JSON row"
found = "tomlctl/src/review/add.rs str_of, line_of"
did = "called"

[[reuse]]
need = "git at a root, flow folders, slashed paths, distinct values, a row's text field"
found = "git_stdin, layout, io::slashed_display, convert::distinct, convert::str_field"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 79"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(a_refused_batch_lists_each_row) or test(an_unknown_run_is_not_found)'"
result = "pass"
```

## What changed

**Finding a run.** `review/store.rs` holds the lookup, its mutable twin and the finished check.
The old `cells::find_run`, `digest::find_run` and `resolve::has_run` are gone, as are the lookups
spelled out in `add`, `cells/append`, `recheck`, `run_show` and `runs`.

The error kind of an unknown run changes from `validation` to `not_found`, now with the store's
path, in these verbs: `review add`, `review cover` (a cell naming a run the store lacks),
`review escalation record`, `review escalation fix` (the same case), `review plan --propose` and
`--ndjson`, `review resolve`, `review run update` and `review run finish`. The message text is the
same. `digest`, `report`, `run show` and `recheck-targets` already answered `not_found`.

**Replays.** `store::replay` returns `(result, unchanged)`. Its closure is a `Fn`, since it may run
twice. `review resolve` and `review escalation record` use it. I read the closures of verdict,
reproduce, triage, settle and reconcile against it: each refuses with an error or returns a value,
and captures nothing it changes, so the shape fits. `reconcile` decides by `report.moved()` today
and not by comparing stores, so check there that the two agree. `review cover` and `review plan`
keep their own replay checks: they compare a seal and a wave, not a whole store. They, `add` and
`resolve` take their read flags from `store::read_args`.

**Refused batches.** `refused_rows` takes anything that displays, so it joins both JSON rows and
the escalation reasons. `refused_batch` puts the `--ndjson` argument on the error.

**List and text fields.** `texts`, `Finding::edited_paths`, `bounds::listed` and
`recheck_targets` read through `strings_of`. `digest::text` is deleted for `str_of`, which `query`,
`runs`, `cover` and `cells/append` also call. The task reader in `cells/propose.rs` calls `str_field`.

**Shared helpers from earlier tasks.** `invalid` is now `errors::refusal` re-exported. `runs.rs`,
`bounds.rs` and `cells/mod.rs` start git through `git_at`, so a `GIT_DIR` a hook exports no longer
picks another repository. A failed git call there no longer carries the repository root as the
error's `file`; its message is unchanged, except that a `merge-base` that cannot start is now named
`git merge-base --is-ancestor`. `store.rs` and `stats.rs` take flow folders from `layout`.

## Left alone

- `review show` on a cell whose run is missing still answers `validation`, with its own message
  naming the cell. The finding does not list that site.
- `survey.rs`, `select.rs`, `triage.rs`, `schedule.rs`, `settle.rs`, `verdict.rs`, `reproduce.rs`
  and `reconcile.rs` still hold their own copies; other tasks hold those files.

## Checks

The task check passed every check it ran, after formatting `digest.rs`, `mod.rs` and `runs.rs`.
The new test `an_unknown_run_is_not_found_from_every_verb` runs thirteen command lines against one
store and also checks that nothing was written. The integration tests under `tomlctl/tests/` and the
reproduce check were not run here; the gate runs them.
