Status: done — the survey's own reader checks a detect table, one rule judges a lens usable, and the catalogue uses the shared fence tracker

```toml run-note
files_touched = [
  "tomlctl/src/review/catalogue.rs",
  "tomlctl/src/review/survey.rs",
  "tomlctl/src/review/cells/propose.rs",
  "tomlctl/tests/review_catalogue.rs",
  "tomlctl/tests/review_survey.rs",
]

[[deviations]]
what = "a detect problem is reported on the key at fault, `signals.<name>.detect.<key>`, and `Detect::parse` returns that key and its problem in place of one string"
why = "the survey's messages already open with the key, a test in review_survey.rs expects `detect.test_lines`, and the narrower field says where to look; reporting everything on `signals.<name>.detect` would have repeated the key in the text and changed that test"
means = "report the error as a schema problem on `signals.<name>.detect`"

[[deviations]]
what = "the validator also refuses a health table the survey can never measure: no `threshold`, neither `count` nor `files` with `window`, or a per-kloc threshold on commits per file"
why = "parse accepts these and the survey then reports the signal unknown in every run, so parse alone would not meet the outcome; `Detect::measure` now holds the rule for both, and the validator's own `test_lines` needs `count` rule moved into it"
means = "keep in the validator the rules that depend on the signal's kind"

[[deviations]]
what = "`check_usable` and the new `check_depth` are free functions"
why = "neither reads the catalogue"
means = "make `check_usable` pub(super), with a sibling for the depth"

[[provides]]
symbol = "review::survey::detect_problem"
path = "tomlctl/src/review/survey.rs"
use = "why the survey would refuse a detect table for a signal of a given kind, as the key and the problem"
changed = "`review catalogue --check` and `review run start` refuse every such table, one problem per signal; a one-string `files` passes, as the survey reads it; a bad glob, `test_lines` or `ui_capture_paths` value is reported by the check and no longer stops the plain, `--vocabulary` and `--owners` listings; a health detector's unknown reasons are reworded"

[[provides]]
symbol = "review::catalogue::check_usable, check_depth"
path = "tomlctl/src/review/catalogue.rs"
use = "refuse an entry that is deprecated, disabled or outside the family, and a lens below its min_depth"
changed = "`review plan --propose --lens +<id>` names a deprecated lens as deprecated and a lens of another family as only that"

[[provides]]
symbol = "review survey --run"
path = "tomlctl/src/review/survey.rs"
use = "the verb's lookup of its run"
changed = "an unknown run is `not_found` with the store's path, where it was `validation`"

[[reuse]]
need = "read a detect table"
found = "tomlctl/src/review/survey.rs Detect::parse"
did = "extended"

[[reuse]]
need = "judge a lens usable in a new cell"
found = "tomlctl/src/review/catalogue.rs check_usable"
did = "extended"

[[reuse]]
need = "track fenced code"
found = "tomlctl/src/tasks/markdown.rs FenceState"
did = "called"

[[reuse]]
need = "one-message validation refusal"
found = "tomlctl/src/errors.rs refusal"
did = "called"

[[reuse]]
need = "start git at a root, and its failure words"
found = "tomlctl/src/git_stdin.rs git_at, git_stdout, git_failed, git_not_started"
did = "called"

[[reuse]]
need = "slashed path text, and a leading BOM stripped"
found = "tomlctl/src/io.rs slashed_display, strip_bom"
did = "called"

[[reuse]]
need = "find a run, refuse a finished one, build the read flags"
found = "tomlctl/src/review/store.rs find_run, find_run_mut, refuse_finished, read_args"
did = "called"

[[tangential]]
kind = "debt"
area = "claude/skills/tomlctl/references/review.md"
summary = "the `review survey` section says a health `window` over 36,500 days is recorded under `unknown`; the catalogue check and `review run start` now refuse that table first"
why = "a reader would expect the run to start, and only a run whose store predates the check can still reach the survey with it"
proposal = "say that the catalogue check refuses it"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 95"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast -E 'test(/^review_(survey|catalogue|vocabulary|runs|cells|propose_admission|propose_slices)::/) | test(/review::/)'"
result = "pass"
```

## What changed

- `review/survey.rs`: `Detect::parse` returns a `DetectProblem` (key and problem). `Detect::measure` settles what a health table measures, and the health evaluation and `detect_problem` both use it. Git starts through `git_at` with the quotePath argument added, so an exported `GIT_DIR` no longer changes what the survey reads. The run lookup, the finished-run refusal and the read flags come from the review store's helpers.
- `review/catalogue.rs`: the validator reports `detect_problem` for each signal with a detect table. `BadPattern`, the glob, shape and boolean checks, the private refusal and the private slashed-path function are gone. That `ui_capture_paths` belongs to diff signals and `test_lines` to health signals stays here, since the survey ignores both elsewhere. Sections and facet headings are found with `FenceState`.
- `review/cells/propose.rs`: a `+id` edit calls `check_usable` and `check_depth`; a `-id` edit keeps `lens_serves` and its words.
- `tests/review_catalogue.rs`: cases for a bad threshold and for a deprecated lens edit. The unit tests in `catalogue.rs` gained the longer fence and the health tables that cannot be measured.
- `tests/review_survey.rs`: `health_window_above_cap_is_refused` expects the 36,501-day window refused at `review run start` with its reason, and still surveys the 36,500-day one.

The index `review catalogue` prints for the shipped catalogue, hashes included, was byte-identical before and after the fence change, and `--check` passes on it.

Request Q9, for `tomlctl/tests/review_survey.rs`: granted.
