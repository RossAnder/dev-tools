Status: done — squeezed labels, raised coloured boxes and pictures over text are reported, alike rows are told apart, and moved words over a picture no longer read as covered

```toml run-note
files_touched = [
  "claude/skills/ui-capture/scripts/geometry-probe.js",
  "claude/skills/ui-capture/scripts/geometry-walker.js",
  "claude/skills/ui-capture/references/report.md",
  "claude/skills/ui-capture/fixtures/faults/web/label-squeezed-to-nothing.html",
  "claude/skills/ui-capture/fixtures/faults/web/card-pulled-over-text.html",
  "claude/skills/ui-capture/fixtures/faults/web/deep-rows.html",
  "claude/skills/ui-capture/fixtures/faults/web/placed-without-hiding.html",
  "claude/skills/ui-capture/fixtures/faults/qml/tst_overlap.qml",
  "tomlctl/src/capture/mod.rs",
]

[[deviations]]
what = "A coloured box in the flow is not held to cover text in a fixed or sticky layer it is not in itself"
why = "The page scrolls past such text, as past a fixed footer it uncovers at its end. Text in an absolute layer is still compared."
means = "take every ground and painted box painted after the text as a cover"

[[deviations]]
what = "A wrapped inline element's ground is measured line by line, not as one box"
why = "The one box around it takes in words before and after it on its lines, so a relative mark in a paragraph would be reported as covering the paragraph."
means = "take the grounds as they are collected"

[[deviations]]
what = "The cover named is the outermost positioned box or stacking context around the coloured box that does not hold the text and does hold the coloured box"
why = "Covers in a layer are already named that way, by coverOf."
means = "take the coloured box itself as the cover"

[[deviations]]
what = "A coloured box in the flow standing inside a form field belongs to the field when its parent holds the field"
why = "A swatch or a button pulled into the field's end is design, as an absolute one there already is."
means = "leave out only an ancestor of the text and a pair checkOverlap reports"

[[provides]]
symbol = "uiCaptureGeometry"
path = "claude/skills/ui-capture/scripts/geometry-probe.js"
use = "the layout breaks of a web state"
changed = "text of a box squeezed to no size is measured while its overflow shows; each faulty element has its own entry, though its path reads like another's; a locator grows past five steps until it matches one element"

[[provides]]
symbol = "uiCaptureReport"
path = "claude/skills/ui-capture/scripts/geometry-probe.js"
use = "what else was measured of a web state"
changed = "probe is web-3; covered also lists coloured boxes in the flow painted over words or a control; boxes with translate, rotate or scale are ordered and clipped as stacking contexts; the ground of wrapped inline text is measured line by line"

[[provides]]
symbol = "holdsFixedInside"
path = "claude/skills/ui-capture/scripts/geometry-probe.js"
use = "whether a style makes a box the containing block of fixed descendants, and so a stacking context"
changed = ""

[[provides]]
symbol = "matchesOne"
path = "claude/skills/ui-capture/scripts/geometry-probe.js"
use = "whether a selector matches exactly one element of a document"
changed = ""

[[provides]]
symbol = "Walker.walk"
path = "claude/skills/ui-capture/scripts/geometry-walker.js"
use = "the layout breaks and the capture report of a QML item tree"
changed = "probe is qml-2; a picture painted over a whole text is reported as an overlap"

[[reuse]]
need = "the properties that make a containing block or a stacking context"
found = "claude/skills/ui-capture/scripts/geometry-probe.js, two lists in measure and stackingOf"
did = "extended"

[[reuse]]
need = "whether one element is painted over another"
found = "claude/skills/ui-capture/scripts/geometry-probe.js isPaintedOver"
did = "called"

[[reuse]]
need = "whether checkOverlap compares a pair"
found = "claude/skills/ui-capture/scripts/geometry-probe.js comparable"
did = "called"

[[reuse]]
need = "whether a box is large enough to show"
found = "claude/skills/ui-capture/scripts/geometry-probe.js isLargeEnough"
did = "called"

[[reuse]]
need = "whether a selector matches one element"
found = "claude/skills/ui-capture/scripts/geometry-probe.js isUniqueId"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 66"
result = "pass"

[[checks]]
command = "bash scripts/verify-shared-blocks.sh"
result = "pass"
```

## What changed

**Web probe** (`geometry-probe.js`, version raised with `WEB_PROBE` in `tomlctl/src/capture/mod.rs`)

- `visuallyHidden` takes a box of 1 px or less for hidden only when its overflow does not show on that axis, or a `clip` or `clip-path` leaves nothing. A box of no size that is not hidden has its text measured and nothing else. A `clip` with four equal sides now counts as leaving nothing at any size.
- `coveredBy` also takes coloured boxes in the flow, through the new `raisedCoverOf`. A see-through colour counts, as it already did for absolute boxes.
- `locator` goes on past five steps while its path matches more than one element, and `checkBounds` remembers the element and the kind.
- One helper, `holdsFixedInside`, holds the property list that `measure` and `stackingOf` each had, with `translate`, `rotate` and `scale` added.

**QML walker** (`geometry-walker.js`, version raised with `QML_PROBE`)

`paintCrosses` excuses a picture holding the whole text only when it is painted below that text. Rectangles are treated as before.

**Fault pages**

- `label-squeezed-to-nothing.html`: the squeezed name, beside labels hidden by overflow, `clip` and `clip-path`, and a folded block.
- `card-pulled-over-text.html`: a card and an empty box over a line each, and one over part of a line, which stays an overlap. Beside them stand an empty box behind words, a plain box, a mark inside a field and a wrapped highlighted phrase, none of which is reported.
- `deep-rows.html`: three rows alike to five levels, two of them faulty and both named.
- `placed-without-hiding.html` gained a translated block over a picture, and `tst_overlap.qml` a picture over a text and one behind a text.

Five throwaway pages were also tried and not kept: a card over text in an open dialog, a fixed footer under the page, an absolute label under a relative box, a coloured box inside a raised section, and `will-change: translate`. Each gave what was expected.

The `covered` row of `report.md` says what is now listed. The integration test that holds the two version constants to the scripts was not run here; the milestone's gate runs it.
