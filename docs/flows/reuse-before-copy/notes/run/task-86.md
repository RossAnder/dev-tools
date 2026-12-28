Status: done — glimpse measures, folds, times and words its text through one helper each

```toml run-note
files_touched = [
  "glimpse/src/plan_state.rs",
  "glimpse/src/rollup.rs",
  "glimpse/src/transcript.rs",
  "glimpse/src/view/activity.rs",
  "glimpse/src/view/details.rs",
  "glimpse/src/view/ego.rs",
  "glimpse/src/view/form.rs",
  "glimpse/src/view/header.rs",
  "glimpse/src/view/inbox.rs",
  "glimpse/src/view/items.rs",
  "glimpse/src/view/layers.rs",
  "glimpse/src/view/legend.rs",
  "glimpse/src/view/markdown.rs",
  "glimpse/src/view/mod.rs",
  "glimpse/src/view/plan_details.rs",
  "glimpse/src/view/task_spec.rs",
  "tomlctl/src/lib.rs",
  "tomlctl/tests/library_facade.rs",
]

[[deviations]]
what = "A form with a multi-select reserves six cells before each option, not the four the detail kept."
why = "The options are indented by two cells and led by the four of `[x] `, so at four the widest option still lost its last two cells and the finding's failure stayed. A select's lead is four, as before."
means = "widest in form.rs swaps only the measuring function"

[[deviations]]
what = "Folding covers every record prose drawn on one row in the task details, item details and Plan surface, beyond the fields the detail lists."
why = "The finding's rule is every record text on one row; stopping at the listed fields would leave the same fault in resolutions, change values, summaries and Plan rows. Shell commands stay as stored, since folding one changes what it says when copied."
means = "the fields named in the detail"

[[provides]]
symbol = "tomlctl::one_line"
path = "tomlctl/src/lib.rs"
use = "fold a text to one line from glimpse"
changed = ""

[[provides]]
symbol = "view::spans_width"
path = "glimpse/src/view/mod.rs"
use = "the width in cells of a row of spans"
changed = ""

[[provides]]
symbol = "rollup::span"
path = "glimpse/src/rollup.rs"
use = "seconds between two stored stamps, an open end running to now"
changed = "gives none, not 0, for a bad stamp or a span that runs backwards; the totals still count 0"

[[provides]]
symbol = "rollup::epoch_seconds"
path = "glimpse/src/rollup.rs"
use = "a system time as the `now` that span and rollup take"
changed = ""

[[provides]]
symbol = "plan_details::probe_verdict"
path = "glimpse/src/view/plan_details.rs"
use = "the word and style an accept entry or premise's probe reads as"
changed = "task details now show a recorded verdict when the probe is skipped, and `unprobed` for an empty one"

[[provides]]
symbol = "plan_state::headline"
path = "glimpse/src/plan_state.rs"
use = "the first line of a decision, for a view that gives it one row"
changed = ""

[[provides]]
symbol = "plan_state::or"
path = "glimpse/src/plan_state.rs"
use = "a value, or fallback text when it is empty"
changed = ""

[[provides]]
symbol = "plan_state::UNPROBED"
path = "glimpse/src/plan_state.rs"
use = "the word for a probe with no recorded verdict"
changed = ""

[[provides]]
symbol = "plan_state::rows"
path = "glimpse/src/plan_state.rs"
use = "the rows of the Plan surface"
changed = "a cell whose text holds line breaks shows a space for each, where the lines ran together"

[[reuse]]
need = "cut text to a width in cells"
found = "glimpse/src/view/mod.rs truncate"
did = "called"

[[reuse]]
need = "measure text in cells"
found = "glimpse/src/view/mod.rs text_width"
did = "called"

[[reuse]]
need = "measure a row of spans"
found = "glimpse/src/view/markdown.rs spans_width"
did = "extended"

[[reuse]]
need = "fold text to one line"
found = "tomlctl/src/convert.rs one_line"
did = "extended"

[[reuse]]
need = "the time between two stamps"
found = "glimpse/src/rollup.rs span"
did = "extended"

[[reuse]]
need = "a short elapsed time"
found = "glimpse/src/view/fmt.rs duration"
did = "called"

[[reuse]]
need = "how a probe's verdict reads"
found = "glimpse/src/view/plan_details.rs verdict_style"
did = "extended"

[[reuse]]
need = "fallback text for an empty value"
found = "glimpse/src/plan_state.rs or"
did = "extended"

[[reuse]]
need = "the first line of a decision"
found = "glimpse/src/plan_state.rs, written out inside rows"
did = "extended"

[[reuse]]
need = "right-align a label by its width in cells"
found = ""
did = "new"

[[tangential]]
kind = "debt"
area = "glimpse/src/view"
summary = "links.rs, selector.rs and themes.rs size their overlays with the title's character count, where the rows inside are measured in cells."
why = "A title holding double-width text would be cut although the pane has room."
proposal = "Measure those titles with view::text_width."

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 86"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path glimpse/Cargo.toml -E 'test(a_link_to_a_contract_of_several) | test(a_two_line_input) | test(view::task_spec) | test(view::ego) | test(view::details) | test(view::inbox) | test(view::layers) | test(transcript::)'"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path glimpse/Cargo.toml -E 'test(a_span_with_a_bad_end) | test(a_probe_reads_by_its_record) | test(the_panel_) | test(plan_state::tests) | test(plan_details_) | test(view::form)'"
result = "pass"
```

## What changed

- `view/mod.rs` holds `spans_width`; the copies in markdown, items and inbox, and markdown's
  `str_width`, are gone. header, legend, layers and details call it for their inline sums.
- `view/ego.rs` lost its own `truncate`. Wrapping, cutting and right-aligning go by cells, the last
  through a small private `right_aligned`.
- `view/form.rs` sizes the modal in cells.
- `tomlctl::one_line` replaces inbox's `one_line` and transcript's `collapse`. The one-row prose of
  item details, task details, Plan details and Plan rows is folded with it.
- A task's Links section shows a decision's first line, through the `headline` that Plan rows and
  `Cited by` also use.
- `probe_verdict` decides the verdict for task details and Plan details; task_spec's `verdict` is gone.
- `or` has one version. A task's change to an empty value reads `(empty)`.
- `rollup::span` times agents, segments, runs, the activity panel and the agent chip.
- The activity panel uses `fmt::duration`: `12m34s`, `2h06m`, and days past 24 hours. The agent chip
  keeps its shorter `1h02`.

Copying a record from the details panel now gives folded prose too, a space for each line break.

## Request

Q7, one change item, granted: the third accept entry said a two-line decision draws with a space
between its lines, while the task's detail asks for its first line as the other two views do. The
entry was reworded to the first line. As the ruling asks, `a_two_line_input_draws_on_one_row` asserts
both the folded input and the decision's first line in a task's Links section.

## Checks

The call before the last test-only edit passed all 28 checks. In the last call, 27 passed and the
workspace clippy was reported as noise: tomlctl's library did not compile because of an in-flight edit
in `tomlctl/src/review/survey.rs`, which this task does not hold.
