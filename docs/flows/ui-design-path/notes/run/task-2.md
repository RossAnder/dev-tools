Status: done — the web probe reports cut and spilled content against the nearest visible edge or clip, and the three known false alarms are gone

```toml run-note
files_touched = [
  "claude/skills/ui-capture/scripts/geometry-probe.js",
  "claude/skills/ui-capture/fixtures/faults/web/",
]

[[deviations]]
what = "Offscreen is measured on the same items as the other two kinds, and names the outermost block that is out on that side"
why = "The spec defines all three kinds over an item. The old rule reported an empty wrapper with a negative margin, which nobody sees. The alternative, keeping the old offscreen test beside the new rule, keeps that false alarm"
means = "replace checkOverflow"

[[deviations]]
what = "Placed content is judged more leniently: an absolute box or picture may stand over a visible edge, absolute text is reported only when it crosses the edge, and fixed content and a legend are never a spill. A picture or box pulled over an edge by its own negative margin is not a spill either. All are still reported when a clip cuts them, save an empty absolute painted box"
why = "Corner badges, menus, avatars over a banner and legends stand over an edge on purpose. The spec does not name them, and judging them strictly would raise false alarms"
means = "one that crosses the edge of its own painted or bordered container is overflow"

[[deviations]]
what = "Text is measured by the ink of its glyphs up and down, with 6% of its height as slack, and not by its line box"
why = "A line box is taller than its glyphs, so a heading with line-height 1 on a coloured ground passed its edge with nothing visibly wrong"
means = "measure text against the nearest visible edge"

[[deviations]]
what = "Labels inside an inline svg are also measured against the svg's own edge"
why = "A chart label cut at the edge of its chart is cut text a person sees, and nothing else reported it"
means = "measure text, images and painted boxes"

[[tangential]]
kind = "debt"
area = "claude/skills/ui-capture"
summary = "SKILL.md's example entry and one example in references/defects.md quote a detail of the form scrollWidth above clientWidth, which the probe now writes only for a page wider than its window"
why = "The two documents show a detail text that captures no longer hold"
proposal = "Quote the new form, such as: text [57,81 714x14] spills 268px past the right edge of <selector>"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 2"
result = "pass"

[[checks]]
command = "bash claude/skills/ui-capture/scripts/render.sh --self-test"
result = "pass"
```

## What changed

- `geometry-probe.js`: `checkOverflow` is gone. Each piece of text, picture, form control and box with a visible edge is followed outwards, side by side, to the first clip or visible edge.
  - Past a clip it is `clipping`. Past a visible edge with no clip further out it is `overflow`. Past the window sideways or above, with neither in between, it is `offscreen`.
  - A visible edge is a border on that side, a shadow, a background image, or a background colour different from the one behind it.
  - A scroller limits its content to its own edge. Content before the start of a scroller, which cannot be scrolled to, counts as cut.
  - An ellipsis excuses only the inline content of the block that draws it. A flex row with `text-overflow` draws none, so its cut text is reported. `line-clamp` excuses the bottom edge.
  - The entry names the content and not its container. A group pushed wholly out of its box is one entry.
  - The content of a closed `details` is no longer measured, for overlap too.
- `fixtures/faults/web/`: 12 new pages.
  - Faults: `label-past-bordered-box` (the planted 12 px spill, in a child and in the box itself), `row-cut-at-card-edge`, `number-wider-than-cell`, `ellipsis-not-drawn`, `chart-label-cut`, `block-out-of-window`, `group-pushed-out-of-box`.
  - Clean: `long-input-value`, `shortened-text`, `negative-margin-footer`, `row-half-scrolled`, `placed-over-an-edge`.

`geometry.json` keeps its four kinds and its three keys.

## Evidence

- All 29 fault and clean pages match what they name.
- The probe as it stood before this change fails ten of the first eleven new pages, the three known false alarms among them; `row-half-scrolled` passes on both. It was not run over `group-pushed-out-of-box`, and `row-cut-at-card-edge` and `placed-over-an-edge` were edited after that run.
- Over the skill's own fixture states, the only one that reports anything is still `web-05`, the planted label spill. A scratch dashboard page with a sticky bar, cards, badges and a truncating table column gave no report.

## Known limits

- The private web project's states were not replayed, so the false-alarm rate on a real application is not measured for this version.
- Content hidden entirely by a clip is not reported, since no part of it shows. Text of which only some lines are hidden is.
- A picture deliberately cropped by a frame with `overflow: hidden` is reported as `clipping`, as a frame's `scrollWidth` was before.
- An inline chip whose padding passes a tight painted parent by 2 px is reported.
- Generated content (`::before`, `::after`) and slanted svg labels are not measured.
- The `defects.md` and `SKILL.md` lines named above belong to files other tasks hold, so they were left.
