Status: done — a QML project can measure a window with one shared script and gets the same kinds as a web capture

```toml run-note
files_touched = [
  "claude/skills/ui-capture/scripts/geometry-walker.js",
  "claude/skills/ui-capture/fixtures/faults/qml/",
  "claude/skills/ui-capture/fixtures/self-test.sh",
]

[[deviations]]
what = "A text past a visible edge of the painted box it sits in is overflow too, a Rectangle laid under its siblings to fill their parent counting as that box"
why = "A Text with no width set is as wide as its content, so a label too long for its button would never exceed its own box. The web probe reports the same case"
means = "a Text whose contentWidth or contentHeight exceeds its box with no elide is overflow"

[[deviations]]
what = "Vertical cuts and crossings are measured on the estimated ink of the glyphs, from baselineOffset and font.pixelSize, and a text may stand 15% of a line outside its own box unreported"
why = "A line's box is taller than its glyphs, so a 17 px high label at 16 px text would be a fault that nobody can see. The cost: a spill of a pixel or two past an invisible box goes unreported"
means = "a Text whose contentWidth or contentHeight exceeds its box with no elide is overflow"

[[deviations]]
what = "Crossings that scrolling clears, and pinned list headers, section labels and scroll bars over rows, are not reported; an opaque box holding content over text goes under covered, and the texts it hides are not overlaps"
why = "QML has no fixed or sticky position to tell a layer by, so the walker uses paint order and the flickables. Without this every bar over a scrolling list would be a fault"
means = "two visible texts crossing are overlap, and a painted box over text as on the web"

[[deviations]]
what = "A row cut by a Flickable that no scrolling can bring into sight, because contentHeight or contentWidth is too small, is clipping"
why = "In QML the content size is set by hand, so this fault exists there and not on the web"
means = "not a row half scrolled out of a Flickable"

[[deviations]]
what = "UI_CAPTURE_SKIP_QML=1 leaves the QML part out even where qmltestrunner is installed, and says so"
why = "The name says skip; the spec only states the case with no runner"
means = "exits 1, unless UI_CAPTURE_SKIP_QML=1"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 4"
result = "pass"
```

## What changed

- `geometry-walker.js`: `walk(root, {must_fit, theme})` returns `{geometry, report}`, both optional arguments. It has no import and tells items apart by the properties they have. The version is `WALKER_VERSION`, now `qml-1`. The report also carries stray blocks and stray numbers in a column, by the web probe's rules.
- `fixtures/faults/qml/`: four test files, for text, clipping, overlap and alignment, sharing `FaultCase.qml`. Each names every entry it expects, so anything more fails too. They cover the six cases the spec lists, each fault with a clean sibling.
- `fixtures/self-test.sh`: runs them before the web pages, with the offscreen platform and no platform theme.

## Evidence

- The self-test passes with all QML test files and 37 web pages. Its other branches were run by hand: skipped by the variable (exit 0), a runner that fails (exit 1), and no runner found (the message is printed).
- A scratch window with about twenty Qt Quick Controls was walked in the Basic, Fusion and Material styles. It showed one false report, the half-turned rows of a Tumbler, which is corrected and has a test. The Basic and Material windows were walked again after that fix, Fusion was not.
- All of this ran on Qt 6.12.1. No other Qt version was tried.

## For the work that builds on this

- An unmarked dialog or menu over text is a `covered` entry. A `Popup` is not an item, so its `background` and `contentItem` each need `captureOverlay`. The contract text should say so.
- A marked item is left out of every check, not only overlap and `covered`, as this task's spec says. On the web a marked element is still checked for being cut or out of the window.
- `errors` is the capture command's to collect, as on the web.
- `truncated` also lists text cut by `maximumLineCount` with no ellipsis; its detail says which.
- Not measured: what a Canvas, a Shape or a shader draws, and slanted text crossing other text.
- A label over a part-filled bar is reported as an overlap, as on the web, and needs the mark.
- A border of exactly 1 px of opaque black is not seen, because an unset border reads the same.
- A pager's hidden pages count in `content`, so a state holding one should not be declared `must_fit`.
- No real QML project was walked, so the false-alarm rate on one is not known.
