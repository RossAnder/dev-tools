Status: done — the four test gaps are closed, printed passage names and block-quoted rules are found, and the web probe no longer misses content below the window or reports the three clean layouts

```toml run-note
files_touched = [
  "tomlctl/tests/plan_page.rs",
  "tomlctl/tests/design.rs",
  "tomlctl/tests/plan_surface.rs",
  "tomlctl/src/design/passages.rs",
  "tomlctl/src/capture/mod.rs",
  "claude/skills/ui-capture/scripts/geometry-probe.js",
  "claude/skills/ui-capture/fixtures/faults/web/drawer-below-window.html",
  "claude/skills/ui-capture/fixtures/faults/web/dialog-below-window.html",
  "claude/skills/ui-capture/fixtures/faults/web/shell-cuts-rows.html",
  "claude/skills/ui-capture/fixtures/faults/web/placed-over-an-edge.html",
  "claude/skills/ui-capture/fixtures/faults/web/tight-figure-and-slanted-heads.html",
  "claude/skills/ui-capture/fixtures/faults/web/scaled-cards.html",
]

[[deviations]]
what = "A page that cannot scroll is not measured below the window while a modal dialog or a painted backdrop covers it"
why = "Dialogs commonly set overflow hidden on the body while open. Measuring then would report every long page behind an open dialog as broken."
means = "pastWindow measures the bottom whenever the overflow that applies to the window is hidden or clip"

[[deviations]]
what = "Content waiting wholly below the window is not reported when a box around it is the fixed one, is moved by a transform, or is placed outside its holder; nor is an empty painted box placed over the bottom edge"
why = "A closed bottom sheet is hidden on purpose, as content parked left, right or above already is."
means = "pastWindow measures the bottom of every fixed item"

[[deviations]]
what = "A placed label's ground excuses a crossed edge only on a side where the text is still on that ground"
why = "Words that run out of the label and over the field's border are a real spill."
means = "a crossed edge is design whenever the placed box paints a ground"

[[deviations]]
what = "Two texts overlap when their line boxes cross by more than the usual 2 px and their glyph boxes meet at all, not by more than 2 px"
why = "In the existing fault page plain-bar-over-rows.html the glyph boxes cross by exactly 2 px and it must stay reported. In the tight figures the glyph boxes stand 9 px or more apart."
means = "take the crossing of two texts from inkOf(a) and inkOf(b)"

[[deviations]]
what = "Documents::find tries the name as given first, and strips leading # marks only when that opens nothing"
why = "With `#1 rule` and `1 rule` both in a document, comparing the stripped name in the same pass would open the wrong one."
means = "one comparison with key(name) added beside the stripped one"

[[provides]]
symbol = "uiCaptureGeometry"
path = "claude/skills/ui-capture/scripts/geometry-probe.js"
use = "the layout breaks of a web state"
changed = "reports content below the window that no scrolling reaches; no longer reports a label in a gap of its field's border, tight lines whose glyphs stand clear, or neighbouring slanted texts; measures clips, borders and padding right in a scaled or zoomed box; an overlap of two texts is given in glyph boxes; turned text is measured by its whole line box"

[[provides]]
symbol = "uiCaptureReport"
path = "claude/skills/ui-capture/scripts/geometry-probe.js"
use = "what else was measured of a web state"
changed = "probe is web-2; content counts what a clipping body hides and what is out of reach below the window; a bar over rows of a page that cannot scroll is reported as covering them; whether a block is centred is judged right in a scaled box"

[[provides]]
symbol = "scaleOf"
path = "claude/skills/ui-capture/scripts/geometry-probe.js"
use = "turn layout pixels of an element into window pixels"
changed = ""

[[provides]]
symbol = "inkOf"
path = "claude/skills/ui-capture/scripts/geometry-probe.js"
use = "the glyph box of a measured text, worked out once per item"
changed = "the result is kept on the item; text turned by a transform keeps its line box"

[[provides]]
symbol = "Documents::find"
path = "tomlctl/src/design/passages.rs"
use = "the passage a name means"
changed = "opens every name the outline prints, one opening with # or cut inside a word included"

[[provides]]
symbol = "says"
path = "tomlctl/src/design/passages.rs"
use = "whether a text holds the words of a quote"
changed = "a rule wrapped in a blockquote is found, quoted with or without the > marks"

[[reuse]]
need = "the glyph box of measured text"
found = "claude/skills/ui-capture/scripts/geometry-probe.js inkOf"
did = "extended"

[[reuse]]
need = "whether text is slanted"
found = "claude/skills/ui-capture/scripts/geometry-probe.js isSlanted"
did = "extended"

[[reuse]]
need = "whether an element is an open modal dialog"
found = "claude/skills/ui-capture/scripts/geometry-probe.js isTopLayer"
did = "extended"

[[reuse]]
need = "the scale a transform or zoom gives an element"
found = ""
did = "new"

[[tangential]]
kind = "debt"
area = "claude/skills/ui-capture/references/report.md"
summary = "The example capture.json shows probe web-1, and the shipped web probe is web-2"
why = "A reader copying the example sees an older version than the script writes"
proposal = "write web-2 there, or a version-neutral web-<n>"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 65"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^(plan_page|design|plan_surface|capture_check)::/) | test(/design::passages/) | test(/plan::(critique|page)::/)'"
result = "pass"
```

## What changed

**Tests**

- `tomlctl/tests/plan_page.rs`: the finished page must name a measured break in a picture the critic never saw. A round that read only a new state must keep round 1's dull verdict.
- `tomlctl/tests/design.rs`: the parts test, renamed, also covers a document with two "Choosing a part" headings. A new test feeds each printed outline name back through `--opens`: a heading opening with `#`, a long heading and a long item without spaces, and a heading of marks alone.
- `tomlctl/tests/plan_surface.rs`: `surface set` and `surface remove` refuse a dropped milestone and leave the store's bytes alone.

**Passages** (`tomlctl/src/design/passages.rs`)

`says` drops the leading `>` marks of each line on both sides, with a unit test. `find` is described under the deviations. A bare `#` given as a name now opens a passage whose heading starts with `#`, when there is one.

**Web probe** (`geometry-probe.js`, version raised with `WEB_PROBE` in `tomlctl/src/capture/mod.rs`)

- Below the window: each item knows the fixed box that pins it. The bounds checks run after the walk, once it is known whether a dialog is open. The body clips when the root sets an overflow of its own.
- When a body clips, a row wholly below its edge gives no entry of its own, as with any clipping box. The row that is cut does, and `content` gives the full height. When only one of the two elements hides overflow, the rows are reported as offscreen, under their outermost box.
- Scale, slant and field labels follow the findings' fixes. Slanted text next to upright text is still compared by its box.
- `geometry.json` keeps its four kinds.

Of the pages below, the committed probe gave an empty list for the drawer, dialog and shell pages, and false entries for the label, tight-figure and scaled-card pages. Now each gives what it names. After that comparison the border came off the small card in `scaled-cards.html`; the old probe was not run on that version.

Thirteen throwaway pages were also tried and are not kept. They include a body-only and a root-only hidden overflow, a page locked behind a dialog, a click-through toast layer, a footer placed in a tall drawer, a parked panel, scrolled pages with fixed headers, and turned and turned-back text. Each gave what was expected of it.
