Status: done — a web capture now leaves a capture.json with its size, fit, logged errors, covers, stray blocks and shortened text

```toml run-note
files_touched = [
  "claude/skills/ui-capture/scripts/geometry-probe.js",
  "claude/skills/ui-capture/scripts/render.sh",
  "claude/skills/ui-capture/fixtures/capture.sh",
  "claude/skills/ui-capture/fixtures/self-test.sh",
  "claude/skills/ui-capture/fixtures/faults/web/",
]

[[deviations]]
what = "A fixed or absolute bar along the top or bottom of the window, at least half its width and at most half its height, is not a cover while the content under it can still be scrolled clear of it"
why = "covered is a fault, and a pinned bar over a page that scrolls is ordinary. Strict reading would fault every such page. A bar over the last row of a page that cannot scroll further is still reported"
means = "covered lists a fixed or absolute box lying over text or a control"

[[deviations]]
what = "Over a control, a cover is reported when it hides half a form field's height or the middle of a button's or link's icon. A field's own label, and an absolute part lying inside the field, are not covers"
why = "Counts on an icon's corner, search glasses, clear buttons and floating labels are ordinary design. The cost: an absolute box wrongly placed wholly inside a field goes unreported when both share a positioned parent"
means = "covered lists a fixed or absolute box lying over text or a control"

[[deviations]]
what = "One covered entry per covering box, naming what it hides most of and how many more"
why = "An unmarked panel over a list would otherwise give one fault for each row"
means = "none suggested; a choice the spec leaves open"

[[deviations]]
what = "A block 16 px or more off its peers is read as an indent, and two blocks off by a similar small step as a second level; neither is reported. Blocks centred in their parent or set against its far side are left out"
why = "The spec gives the lower bound of 2 px and no upper one, and indented and centred pages must stay clean"
means = "the left edge of one block against three or more stacked peers"

[[deviations]]
what = "content adds, on each axis, what the inner scroller hiding the most still holds back to the page's own size"
why = "A list 700 px tall in a 500 px box inside an 800 px window has to scroll, though 700 is less than 800. Taking the larger of the two heights would call that a fit"
means = "content is the size the content wanted, the tallest inner scroller included"

[[deviations]]
what = "A picture, script or stylesheet that fails to load counts as a logged error; the browser's ResizeObserver loop notice does not"
why = "The browser logs the first as an error, and the second is raised by layouts with nothing wrong"
means = "collects page errors and console errors"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 3"
result = "pass"

[[checks]]
command = "bash claude/skills/ui-capture/scripts/render.sh --self-test"
result = "pass"
```

## What changed

- `geometry-probe.js`: `window.uiCaptureReport({must_fit, theme})` returns the state's `capture.json` object, all but `errors`, which only the capture command can collect. The walk is shared with `uiCaptureGeometry`, whose result is unchanged. A cover must be painted above what it covers, worked out from CSS stacking order, so a picture behind words is quiet. The version is the constant `PROBE_VERSION`, now `web-1`.
- `render.sh`: merges the state into `capture.json` beside `geometry.json`, and takes `--must-fit`. A short script placed right after the page's doctype collects errors before the page's own scripts run; the page keeps its standards mode, charset and `html` attributes. Lists with nothing in them are left out.
- `fixtures/capture.sh`: writes each terminal state's declared columns and rows. It now needs node.
- `fixtures/self-test.sh`: a page may name an `expected-capture` object; every page is also checked for unexpected errors, covers, stray blocks and shortened text. A second test renders two states into one directory, one with `--must-fit`.
- `fixtures/faults/web/`: eight new pages, and expected entries on two older ones.

## Evidence

- All 37 pages match in both files. The older pages act as a false-alarm check; they showed one false cover, between two boxes parked out of the window, which is corrected.
- The debug build of `tomlctl capture check` read a capture made by `fixtures/capture.sh` with no fault and reported the planted breaks among its states. That is the interface contract's condition, run by hand with the already built binary, not by its own command.
- Scratch pages with a comment and a two-line doctype, a byte-order mark, and no doctype kept their layout mode and charset.

## For the work that builds on this

- An open menu, dialog or tooltip with no overlay mark is a `covered` fault when it lies over text. The contract text should say so plainly.
- The private web project's states were not replayed, so the false-alarm rate on a real application is not measured for `covered` or `alignment`.
- An error thrown inside a separate script file loaded from disk may arrive only as "Script error.", since browsers hide details across file origins. This was not tested.
- Generated content (`::before`, `::after`) is not seen as a cover. A block shifted by padding rather than position is not seen as out of line.
- `shellcheck` is not installed here, so the scripts were not linted with it.
