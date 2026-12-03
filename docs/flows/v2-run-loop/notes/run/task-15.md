Status: done — the geometry probe clips each measured box to its scrolling ancestors before the overlap check; scrolled-list fixture added

```toml run-note
files_touched = ["claude/skills/ui-capture/scripts/geometry-probe.js", "claude/skills/ui-capture/fixtures/web/scrolled-list.html"]

[[deviations]]
what = "The clip rect follows CSS containing blocks: an absolute box takes the clip of its nearest positioned or transformed ancestor, a fixed box only that of a transformed ancestor, rather than every clipping ancestor"
why = "Overflow does not clip an absolute or fixed descendant whose containing block sits above the scroller; clipping it anyway would drop a visible menu or tooltip from the overlap check. The alternative, plain ancestor inheritance as the boolean did, was simpler but wrong for those boxes"
means = "Carry each element's clip rect through the DOM walk"

[[deviations]]
what = "The offscreen skip now keys on that containing-block-aware clip, so an absolute or fixed box that escapes a non-positioned scroller is checked for offscreen where the boolean skipped it"
why = "Such a box is not cut by the scroller and can genuinely sit outside the viewport; the skip is otherwise unchanged (any clipping ancestor still skips the check)"
means = "keeping the offscreen skip as it is"

[[deviations]]
what = "An element's own direct text is also cut by its own overflow box, while a replaced element's border box is cut only by its ancestors"
why = "A scroller's own text scrolls inside it just like its children do"
means = "intersect every measured box with it before the overlap check"

[[checks]]
command = "node --check claude/skills/ui-capture/scripts/geometry-probe.js"
result = "pass"

[[checks]]
command = "bash -c 'd=$(mktemp -d) && bash claude/skills/ui-capture/scripts/render.sh --size 640x480 claude/skills/ui-capture/fixtures/web/scrolled-list.html \"$d\" scrolled && ! grep -q overlap \"$d/geometry.json\"'"
result = "not-run"

[[checks]]
command = "bash claude/skills/ui-capture/scripts/render.sh --self-test"
result = "not-run"

[[checks]]
command = "planted visible overlap outside any scroller still reported (render.sh on an inline page)"
result = "not-run"
```

## What changed

`claude/skills/ui-capture/scripts/geometry-probe.js`: the walk's per-element `clipped` boolean is replaced by `clip`, a rect (null when no ancestor clips), plus `absClip` and `fixedClip` for absolute and fixed children. A clipping or scrolling element (not html or body) narrows the clip to its padding box (`clientLeft/Top/Width/Height`) on each axis whose overflow is not `visible`, intersected with the clip it sits in. Every measured box (own text line boxes, or a replaced element's border box) is cut by `clipTo` before it goes into the overlap list, and a box with nothing left is dropped. The offscreen check still skips any box with a clip. `checkOverlap` is unchanged; clipped boxes carry `right`/`bottom` so its sort and break still work. Outside any scroller the clip is null and boxes pass through untouched, so a visible overlap there is reported as before.

`claude/skills/ui-capture/fixtures/web/scrolled-list.html`: new standalone page with a heading, a 120 px `overflow: auto` list of ten rows scrolled to `scrollTop = 60` by an inline script, and a footer. It is not added to `states.txt` (not this task's file).

## Checks

All three accept checks are marked `Run by: gate` and write a build (the headless render), so they are left to the gate; only a syntax check was run. render.sh shows uncommitted edits from a sibling task, untouched here.
