Verdict: The probe skips offscreen for any box under a clipping or scrolling ancestor (geometry-probe.js:179, :204) but still feeds every text box to the overlap check unclipped (geometry-probe.js:196-199), so rows scrolled out of a list overlap the content around it (R13). A fixed-size iframe lays out below 500 px without --allow-file-access-from-files, since postMessage crosses file:// origins (render.sh:259-276 is the part to replace). visual.md:231 sets the cap at two fix rounds, so the last pass is `<r>` = 3, and the doc should say that once in those terms.

## Answer

1. **How the probe decides a box is in view.** It never asks whether a box can be seen. While it walks the DOM, each element inherits `clipped` from its parent, and `clipped` turns on below any non-root element whose `overflow-x` or `overflow-y` is not `visible` (geometry-probe.js:204, `clipsOrScrolls`). The `offscreen` check runs only when `!mine.clipped && !mine.offscreen` (:179). It flags a box that crosses left, right or the top of the document, measured against `documentElement.clientWidth/Height` (:126-127, :180-183), and it never flags a box below the fold. So a box under a scroller is never called offscreen.
2. **Why rows scrolled out of view still count (R13).** The clip state only gates the offscreen check. Every visible element's own text line boxes, or its rect for a replaced element, still go into `items` for `checkOverlap` (:196-199), at their raw client rects with no intersection against the scroller's visible box. `checkOverlap` (:249-278) compares boxes in the same layer, and the layer changes only at `position: absolute|fixed` (:173, :197, :202). A row scrolled above or below an in-flow `overflow:auto` list therefore sits geometrically on top of the heading or footer beside the list, and is reported as `overlap`. I reproduced this with render.sh, below. Fix: carry a clip rect in `info`, the intersection of each clipping ancestor's padding box (or client box), intersect each item's rect with it before pushing, and drop the item when nothing is left. That is one file, geometry-probe.js. Add a fixture state, such as a scrolled list with a footer, to `fixtures/web/` or to render.sh's `--self-test` so the fix stays tested.
3. **What lets the probe lay out below 500 px.** The `--screenshot` pass already honours WxH. Only the `--dump-dom` pass is stuck: its top-level viewport never goes below 500 px wide, and the three-attempt widening loop (render.sh:255-276) then dies at :276. A host page that holds an `<iframe width=W height=H>` around the probe-injected page gives the child exactly WxH (measured 320x360 inside a 640x480 window). The child can post its result with `parent.postMessage(...,'*')`, which reaches a file:// parent, so `--allow-file-access-from-files` is not needed, contrary to the backlog item's guess. The host writes the result onto its own `<html>` attribute for `--dump-dom`. The iframe is sized exactly, so the window-frame shortfall stops mattering, and the widening loop and its viewport check could go entirely. The window only has to be at least the iframe plus the frame, for example max(W,500)+margin. Changes: `driver_js` posts instead of setting attributes, a host wrapper file is added, and the viewport loop is removed. All of it sits in render.sh, so it is one file. Residual risk: a page that checks `window.top === window` or uses `top.*` behaves differently inside a frame, but the mocks and fixtures render.sh serves are static. Keep the screenshot pass top-level, since it already honours the size.
4. **Round cap (B-6024ee29).** `<r>` = the highest minted `visual <id> round <n>` + 1 (visual.md:25-31). Fix tasks are minted under the pass's `<r>`, so passes `<r>`=1 and `<r>`=2 both mint. "After round 2 mints nothing" (visual.md:231) therefore stops on the third pass, `<r>`=3, and that pass's `--round <r>` is what the acceptance records (:256). gate.md:162-168 counts its cap the same way, as fix rounds minted. The ambiguity comes from using "round" for both a pass and a fix round. The fix is to state the cap once, as fix rounds, and to name the last pass by its `<r>`. Suggested wording for :231: "Two fix rounds at most: passes `<r>` = 1 and 2 may mint; pass `<r>` = 3 is the last pass and mints nothing." Then reword each "after round 2" or "failed after round 2" to "on the last pass (`<r>` = 3)", and give the report line one variable, since visual.md:236 prints `<n>` in the text but `<r>` in the path. Sites: visual.md:3, 165, 231, 233, 236, 243, 248; report.md:38; finish.md:111. SKILL.md:59 and :76 already say "two fix rounds" and stay as they are. tomlctl's `plan run visual` puts no bound on `round` (run_visual.rs), so the change is prose only. The other option, stopping on pass 2 (one fix round), would change behaviour. That needs a decision and would disagree with gate.md.

## Findings

- **Library/API or file**: claude/skills/ui-capture/scripts/geometry-probe.js:196 `uiCaptureGeometry` (items push), with :204 `clipped`
- **Source**: render.sh --size 640x480 on a scratch page with an `overflow:auto` 120 px list of 10 rows at `scrollTop=60`, plus a heading and a footer. Output: `"kind": "overlap", "locator": "#title | #list > div.row:nth-child(2)"` and `"#foot | #list > div.row:nth-child(7)"`
- **Evidence-grade**: high
- **Finding**: The overlap check measures text boxes that a scrolling or clipping ancestor hides. Clip each item's rect to its clipping ancestors' visible box before checkOverlap.
- **Details**: `mine.clipped` (:204) is a boolean used only to skip the offscreen check (:179). `items.push({el, rect, layer})` (:199) uses the raw `getClientRects` and `getBoundingClientRect` output. Rows scrolled out of view are in the same layer as the in-flow siblings of their scroller, so they overlap the heading above and the footer below.
- **Counter**: R13's failures came from `offscreen` or `clipping` entries rather than `overlap`. The rdk sessions `0a82a535` and `fc6ab3dc` were not read, so the defect kind in those runs is inferred from the code and the reproduction.
- **Impact on plan / report**: one-file probe fix plus a fixture state. The same clip rect could also replace the boolean so offscreen is judged against the visible box, but that is optional.

- **Library/API or file**: claude/skills/ui-capture/scripts/render.sh:255-276 `render` (viewport loop) and `driver_js` :159
- **Source**: Chrome 158.0.8127.91 headless=new, `--window-size=640,480 --dump-dom host.html`. The host holds `<iframe src=child.html width=320 height=360>`, and the child posts `innerWidth x innerHeight`. Output: `data-host="624x385" data-r="{"vp":"320x360","cw":320,"sw":608}"`. render.sh --size 480x360 still exits 1 with "could not size the probe's viewport to 480x360" while writing the PNG.
- **Evidence-grade**: high
- **Finding**: Run the probe inside a fixed-size iframe of WxH and post its JSON to the host with postMessage. This lays out below 500 px, needs no `--allow-file-access-from-files`, and lets the widening loop go.
- **Details**: The host viewport for a 640x480 window was 624x385, which is the frame shortfall the loop exists to correct. The iframe viewport was exactly 320x360, and its scrollWidth (608) reflected the child's own layout. The child's `postMessage` reached the file:// parent across the opaque-origin boundary.
- **Counter**: a real fixture page that depends on being top-level (`window.top`, `frameElement`, a `position: fixed` layout that assumes the window) would measure differently in a frame. None was found among the files listed in fixtures/web/states.txt, but not every fixture's HTML was read.
- **Impact on plan / report**: one-file change to render.sh. It closes B-7106068f and lets the v2-ui-fidelity D38 workaround (only 500 px or wider) go.

- **Library/API or file**: claude/skills/implement-v2-engine/references/visual.md:231 "Two rounds at most"
- **Source**: visual.md:25-31 (`<r>` = fix rounds minted + 1), :175 (minted under `<r>`), :256 (`--round <r>` on acceptance), gate.md:162-168
- **Evidence-grade**: high
- **Finding**: The cap is two fix rounds and the last pass is `<r>` = 3. State it once in those terms and reword each "after round 2" to name the last pass.
- **Details**: Sites are visual.md:3, 165, 231, 233, 236 (`<n>` in the text but `<r>` in the path), 243 and 248, report.md:38, and finish.md:111. The audit row R13 says "failed visual round 2", which is the misreading the backlog item names.
- **Counter**: the author meant pass 2 to be the last pass. In that case the minting rule at :175 is the bug, not the wording, and the change becomes a behaviour decision for the user.
- **Impact on plan / report**: prose-only edit across three reference files. No tomlctl change is needed.

Coverage: read in full render.sh, geometry-probe.js, visual.md :1-60 and :120-290, gate.md :160-170, the backlog items B-7106068f and B-6024ee29, the audit rows R13 and B-7106068f's evidence note. Ran render.sh on a scrolled-list page (overlap reproduced) and at 480x360 (failure reproduced), and ran a direct headless Chrome iframe and postMessage test. Swept "round 2", "last round" and "failed after round" across claude/ and docs/plans. Ruled out: a tomlctl-side round bound (run_visual.rs has none), the Workflow's round validation (positive integer only, implement-v2-visual.js:82), and the `offscreen` kind as the R13 cause (it is already skipped under a clipped ancestor).
Searched: none beyond the tree. The headless facts rest on local runs of Chrome 158.0.8127.91 on 2026-12-03, not on documentation, and Context7 was not queried for them.

```toml sources
read_at = "2c3bef587bdd23fe1941e58da78365d8990341ca"
dirty = ["docs/flows/v2-run-loop/notes/backlog-B-7106068f.md"]

[[source]]
path = "claude/skills/ui-capture/scripts/geometry-probe.js"
line = 179
claim = "offscreen check runs only for boxes with no clipping or scrolling ancestor"

[[source]]
path = "claude/skills/ui-capture/scripts/geometry-probe.js"
line = 196
claim = "every visible element's boxes go to the overlap check unclipped"

[[source]]
path = "claude/skills/ui-capture/scripts/geometry-probe.js"
line = 204
claim = "clipped is a boolean set below any non-visible overflow"

[[source]]
path = "claude/skills/ui-capture/scripts/geometry-probe.js"
line = 249
claim = "checkOverlap compares same-layer boxes, layer changes only at absolute or fixed"

[[source]]
path = "claude/skills/ui-capture/scripts/render.sh"
line = 255
claim = "viewport widening loop that fails below 500 px"

[[source]]
path = "claude/skills/ui-capture/scripts/render.sh"
line = 276
claim = "the die that fires when the dump-dom viewport cannot reach WxH"

[[source]]
path = "claude/skills/implement-v2-engine/references/visual.md"
line = 31
claim = "visual round r is fix rounds minted plus one"

[[source]]
path = "claude/skills/implement-v2-engine/references/visual.md"
line = 231
claim = "the two-rounds cap statement that reads two ways"

[[source]]
path = "claude/skills/implement-v2-engine/references/gate.md"
line = 168
claim = "the gate counts its cap as fix rounds minted"

[[source]]
path = "claude/skills/implement-v2-engine/references/report.md"
line = 38
claim = "visual failed-after-round report line"

[[source]]
path = "claude/skills/implement-v2-engine/references/finish.md"
line = 111
claim = "failed after round 2 wording"

[[source]]
path = "docs/ideas/v2-usage-audit-2026-12.md"
line = 41
claim = "R13: probe counts rows scrolled out of view"

[[source]]
path = "docs/flows/v2-run-loop/notes/backlog-B-7106068f.md"
claim = "evidence pointer for the sub-500 px failure"
```
