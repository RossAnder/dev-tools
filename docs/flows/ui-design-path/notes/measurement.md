Verdict: One shared web probe can block on overlap, cut content and content spilling past a visible edge once `claude/skills/ui-capture/scripts/geometry-probe.js:16,215,287` are fixed; QML needs its own shared walker with the same checks; alignment stays evidence only, and page-did-not-fit is a fact the project must say it expects.

```toml sources
read_at = "0f5da302a2a4502c2d8dc624ae134dfcbf22b042"
dirty = ["docs/flows/ui-design-path/brief.md"]

[[source]]
path = "claude/skills/ui-capture/scripts/geometry-probe.js"
line = 16
claim = "REPLACED_TAGS keys are upper case, so an inline svg, whose tagName is lower case, never matches"

[[source]]
path = "claude/skills/ui-capture/scripts/geometry-probe.js"
line = 215
claim = "Only absolute and fixed boxes become their own layer; sticky does not"

[[source]]
path = "claude/skills/ui-capture/scripts/geometry-probe.js"
line = 253
claim = "A box that is not replaced is compared only by its own text, so an empty painted box is never compared"

[[source]]
path = "claude/skills/ui-capture/scripts/geometry-probe.js"
line = 287
claim = "checkOverflow reports any scrollWidth or scrollHeight excess, visible or not, and exempts only a sideways ellipsis"

[[source]]
path = "claude/skills/ui-capture/SKILL.md"
line = 72
claim = "The QML guidance compares item bounds with parents and siblings, and names grabToImage on the root item"

[[source]]
path = "claude/skills/ui-capture/SKILL.md"
line = 66
claim = "A text-grid state needs no geometry key today"

[[source]]
path = "claude/skills/ui-capture/fixtures/tui/tui-02.txt"
line = 7
claim = "A planted number one cell right of its column"

[[source]]
path = "claude/skills/ui-capture/fixtures/tui/tui-07.txt"
line = 6
claim = "A planted row that runs through the right border"

[[source]]
path = "docs/flows/ui-design-path/brief.md"
claim = "S5, S8, S9, S15 and the record of what the probe missed"

[[source]]
url = "https://doc.qt.io/qt-6/qml-qtquick-text.html"
claim = "Text.truncated, contentWidth, contentHeight and elide, and that truncated and elide do not cover rich text"

[[source]]
url = "https://tailwindcss.com/docs/theme"
claim = "Only used theme variables are emitted by default; @theme static emits all; a namespace set to initial removes its default utilities"

[[source]]
url = "https://github.com/stylelint/stylelint/blob/main/lib/rules/value-type-custom-property-required-list/README.md"
claim = "An experimental stylelint rule requires custom properties for chosen value types such as color and length"

[[source]]
url = "https://eprints.whiterose.ac.uk/id/eprint/230100/1/althomali2019.pdf"
claim = "Layout failures found from the DOM include ones no person can see; the paper filters them by changing opacity and comparing pixels"
```

## Answer

| Check | Web | QML / Quickshell | Terminal grid | May block |
|---|---|---|---|---|
| Overlap | text, images, inline SVG, painted empty boxes, within one layer | text on text; painted boxes only with an opt-out for fades | no: the grid keeps only the top character | yes |
| Cut or spilled content | measured against the nearest visible edge or clip, not `scrollWidth` | `contentWidth`/`contentHeight` against the box, and against clipping ancestors | a broken border shows a spill; a cut inside a cell does not show | yes |
| Off the window | yes, sideways and above | yes | no | yes, except rows in a scroller |
| Did not fit | page and inner scrollers: content height against window | `Flickable.contentHeight` against `height` | only if the program reports it | only when the state says it should fit |
| Alignment | one block off its peers' left edge | one item off its peers; text baselines | number column, borders, row width | never, evidence only |

- **The project supplies:** each state's window size, whether it should fit, a ready signal, and a mark on deliberate overlays. For looks, it supplies its token file and shared-parts folder.
- **Looks of its own:** scan the source for literals outside the token file, and compare the page's computed colours, sizes and radii with the token values. Report the result; do not block on it.

## Findings

How the numbers were made: the private web project's 142 capture states (18 carry a planted fault, 124 are clean) were replayed in scratch against its existing build. The 124 were replayed again at seven widths, 280 to 1440 px, giving 868 renders. The "prototype" is a scratch copy of the shared probe with the changes below. The build was some hours older than the source.

- **Library/API or file**: `claude/skills/ui-capture/scripts/geometry-probe.js:215`, `uiCaptureGeometry` (sticky layers)
- **Source**: replay of both probes, Chromium 161.0.8219.4
- **Evidence-grade**: high
- **Finding**: Treat `position: sticky` as its own layer. This removes nearly all false overlaps.
- **Details**: On clean states the shared probe reported 26 overlaps; the private web project's copy, which differs in behaviour only by the sticky rule, reported 0. Over the sweep it was 309 against 4. The 4 are all at 280 px; the one I viewed, a label running into an input, is real.
- **Counter**: A sticky bar that wrongly covers content at rest is no longer reported.
- **Impact on plan / report**: Take this fix first; it is already proven in one project.

- **Library/API or file**: `claude/skills/ui-capture/scripts/geometry-probe.js:16` and `:253`, `REPLACED_TAGS` and the item list
- **Source**: scratch fixtures and the same replay
- **Evidence-grade**: high for the fix, medium for its false-alarm rate on other projects
- **Finding**: Compare tag names in upper case, and add empty elements that have a background as items of their own.
- **Details**: With both changes the prototype caught an inline icon and a colour key drawn over text, which the shared probe missed, and added no report on the 124 clean states or the 868 renders. Two rules keep it quiet: skip paint against paint, and skip text lying wholly inside a painted box. A label over a part-filled bar is still reported wrongly, so it needs the overlay mark. Once SVG matches, its inner text is skipped, so chart labels that collide need a separate comparison within one SVG. Marks drawn by a border alone, by `::before`, or in an absolute layer stay unseen as overlaps.
- **Counter**: A project with many part-filled bars under labels would see false overlaps.
- **Impact on plan / report**: Needs an opt-out attribute for the web, matching the one the private QML project already uses.

- **Library/API or file**: `claude/skills/ui-capture/scripts/geometry-probe.js:287`, `checkOverflow`
- **Source**: the same replay, one screenshot viewed, scratch fixtures
- **Evidence-grade**: high for the false alarms, medium for the replacement
- **Finding**: `needs-plan`: measure text, images and painted boxes against the nearest visible edge or clip, instead of `scrollWidth` against `clientWidth`.
- **Details**: All 7 overflow reports on clean states were one form whose sticky footer uses negative margins; nothing looks wrong on screen. Fixtures also raised false alarms for a long value in an input and for text cut by `line-clamp`, which shows an ellipsis. A scratch check of the new kind gave 0 reports on the clean states and the sweep, and still caught the one planted cut. It gave nothing for a planted 12 px spill that `checkOverflow` reports, so its recall is not established.
- **Counter**: If real spills in the harness's own fault set go unreported, keep `scrollWidth` as evidence beside it.
- **Impact on plan / report**: Until this lands, `overflow` should not block by itself.

- **Library/API or file**: page-did-not-fit, new to the probe
- **Source**: the same replay
- **Evidence-grade**: high
- **Finding**: Always report content height against window height, and fail only a state that declares it should fit.
- **Details**: 82 of the 124 clean states are taller than their window, most of them by design, and 40 are captured scrolled. Inner scrollers need the same measurement, because an app shell can be exactly window-sized while its list is cut. Also compare the PNG's own width and height with the declared size.
- **Counter**: If every state were captured at content height, the declaration would be needless, but large images lose detail for a judge.
- **Impact on plan / report**: Adds one field per state to the capture contract.

- **Library/API or file**: alignment, new to the probe
- **Source**: three scratch variants over the 142 states
- **Evidence-grade**: medium
- **Finding**: Ship only narrow alignment checks, as evidence.
- **Details**: A broad check of baselines and text edges gave 92 reports over 37 clean states; those I read were ordinary design, such as indents, centred labels and number badges. Comparing the left edge of three or more stacked peers gave no report on a clean state and caught the planted 7 px shift. A check of number columns gave 5 false reports, all from one inline figure, and missed the planted 40 px step, which the broad check caught. The past 1 to 16 px faults were not replayed, so the catch rate on them is unknown.
- **Counter**: Replaying those past faults could show the narrow check misses most of them.
- **Impact on plan / report**: Supports S9 as written. A must-have such as "figures share a right edge" could name its elements and be measured exactly.

- **Library/API or file**: Qt 6.12.1 and quickshell-git 0.3.2.r11, a QML walker
- **Source**: the private QML project's capture run into scratch, a scratch walker over the same 33 states, and scratch unit and shell files
- **Evidence-grade**: high for what was run, low for shells other than this one
- **Finding**: The probe's JavaScript cannot be reused, but its rules can, as one shared QML walker that takes a root item.
- **Details**: The project's walker checks `Text` only. Its 33 states gave 2 reports, both for one list row cut at the card's edge in a planted state. Comparing painted boxes too gave false overlaps in most list states, all from edge fades, so fades need the overlay mark. `Text.truncated` reports an elided label; a label with no elide shows as `contentWidth` above `width`. `baselineOffset` accounts for vertical alignment. `SKILL.md:72` advises comparing all sibling bounds, which would report every background.
- **Counter**: Custom-painted items, shaders and rich text expose no such measurements.
- **Impact on plan / report**: The project supplies fonts that resolve, fake services, a settled-animation test and `captureOverlay`-style marks.

- **Library/API or file**: Quickshell windows, quickshell-git 0.3.2.r11
- **Source**: scratch shell run with `QT_QPA_PLATFORM=offscreen`
- **Evidence-grade**: high
- **Finding**: Offscreen, a `FloatingWindow` can be walked and captured; a `PanelWindow` cannot load.
- **Details**: `PanelWindow` failed with "No PanelWindow backend loaded". On `FloatingWindow`, `grabToImage` failed on `contentItem` and worked on an item declared inside it.
- **Counter**: A nested Wayland compositor may load a `PanelWindow`; I did not try one.
- **Impact on plan / report**: A project keeps each surface's content in an item apart from its window, and captures that item.

- **Library/API or file**: `claude/skills/ui-capture/fixtures/tui/`, text grids
- **Source**: scratch script over the nine shipped fixtures
- **Evidence-grade**: high for these fixtures, medium beyond them
- **Finding**: A script can check row width in cells, border joins and number columns on a terminal grid.
- **Details**: It caught 2 of the 4 planted faults, `tui-02` (a number one cell off) and `tui-07` (a broken border), with no false report on the five clean grids. It missed `tui-05`, a title cut with no ellipsis, and `tui-09`. The program would have to report a cut itself. Wide characters must be counted as two cells.
- **Counter**: A layout with deliberately open borders would raise false reports.
- **Impact on plan / report**: Terminal states can carry a geometry key too, which `SKILL.md:66` does not ask for today.

- **Library/API or file**: looks a page carries of its own
- **Source**: scratch scan of the private web project's source, and computed styles on 8 of its states
- **Evidence-grade**: medium
- **Finding**: Use a source scan as the main check and computed styles as a second one, both reported and not blocking.
- **Details**: The scan found 19 uses of a literal 11 px text size, 3 of 13 px and 2 of 10 px, and one file with literal colours. The computed check found the same sizes, but also flagged tints mixed from a token, fully round corners and data-scaled colours, so those need allowing. It cannot tell a token from an equal literal. Tailwind emits only used variables unless `@theme static` is set, so read tokens from the token file, not the page. Setting a namespace to `initial` removes its default utilities. For plain CSS, stylelint has an experimental rule requiring custom properties for colours and lengths. In QML, scan for colour literals and numeric `font.pixelSize` and `radius` outside the theme file. For shared parts, list raw controls such as `<button>` outside the shared folder; whether a part suits its use is not measurable.
- **Counter**: A project whose shared parts hold literals on purpose would need those files allowed.
- **Impact on plan / report**: S15 is checkable once the design document names the token file, the shared folder and the allowed exceptions.

Coverage: read in full the shared probe, the private web project's probe, the QML runner script, `SKILL.md` and `defects.md`; read in part both projects' capture files and `render.sh`. Ran the web replay and sweep, 16 web edge fixtures, the QML capture and walker, a Quickshell window test and the terminal script. Ruled out: `scrollWidth` as a blocking test (false alarms), broad baseline checks (false alarms), and pixel comparison to confirm an overlap is visible (not tried; the fixed overlap check gave no false alarm here).
Searched: Context7 for Qt 6 `Text` and `Item` and for stylelint; tailwindcss.com theme page and doc.qt.io Text page, fetched 2026-12-23; one web search on responsive layout failure detection, leading to a 2019 paper read in extracts, the newest dated source seen. Not tried: Firefox, WebKit, a nested compositor, right-to-left pages beyond one fixture.
