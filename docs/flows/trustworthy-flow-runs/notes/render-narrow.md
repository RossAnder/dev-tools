Verdict: Yes, and it already does: render.sh's fixed-size iframe host (claude/skills/ui-capture/scripts/render.sh:211, window floored at 500 px at :293) measures 320x360 and 200x200 states exactly with Playwright's Chromium and its current flags, no --allow-file-access-from-files needed; B-7106068f is stale.

```toml sources
read_at = "1da5f601e6ce5efe1ae63213cc75671b1ef408d5"
dirty = []

[[source]]
path = "claude/skills/ui-capture/scripts/render.sh"
line = 211
claim = "host_html lays the page out in an iframe of exactly WxH, for both the screenshot and the --dump-dom pass"

[[source]]
path = "claude/skills/ui-capture/scripts/render.sh"
line = 175
claim = "the driver hands its result to the host through postMessage(result, '*'), so the host never reads the file:// child's DOM"

[[source]]
path = "claude/skills/ui-capture/scripts/render.sh"
line = 293
claim = "the --dump-dom window is floored at 500 px plus 200 px of margin, so the frame is never clipped or offscreen"

[[source]]
path = "claude/skills/ui-capture/scripts/render.sh"
line = 306
claim = "render dies unless the probe's measured viewport equals WxH, so exit 0 proves the narrow viewport was reached"

[[source]]
path = "claude/skills/ui-capture/scripts/render.sh"
line = 142
claim = "the flag set run_browser passes, unchanged for narrow sizes"

[[source]]
path = "claude/skills/ui-capture/fixtures/web/states.txt"
line = 10
claim = "a fixture state still sized 500 px wide, likely from the D38 workaround"
```

## Answer

Yes. The iframe fix the backlog item proposes has already landed. `dbc1207d` (2026-12-03) added the WxH iframe host for the geometry pass, and `b123417c` (2026-12-04) sent the screenshot through the same host. The backlog item was measured on 2026-11-18, before either commit, and is still `open`.

Run here against HEAD on Linux with the Playwright cache's `chromium-1259` (Chrome for Testing 160.0.8195.19), the only browser render.sh found: `--size 320x360`, `480x360`, `200x200` and `500x360` all exit 0. Each PNG comes out at exactly the asked size, and the geometry report names the narrow viewport ("outside viewport 200x200"). Since render.sh:306 refuses any measured viewport other than WxH, exit 0 means the probe reached that viewport.

No flag beyond render.sh's current set (render.sh:142) is needed. `--allow-file-access-from-files` is unnecessary because the host only receives a `postMessage` (render.sh:175). It never touches the child's DOM, so the opaque origins of the file:// pages never get in the way.

Not verified: Windows or macOS, and Chrome or Edge on PATH. The window floor at render.sh:293 is platform-neutral, but the 2026-11-18 measurement may have come from Windows. A Windows run of `render.sh --size 320x360` would settle it.

Outside this lens: B-7106068f could be resolved, and fixture `web-10 500x560` (states.txt:10) and decision D38's 500 px floor may no longer be needed.

## Findings

- **Library/API or file**: claude/skills/ui-capture/scripts/render.sh:211 `host_html`, :293 `win_w`, :306 viewport check
- **Source**: `bash claude/skills/ui-capture/scripts/render.sh --size 320x360 <page> <out> s` → `exit 0`. `file s.png` → `PNG image data, 320 x 360`. The 200x200 run's geometry.json → `"box [8,8 202x52] outside viewport 200x200"`
- **Evidence-grade**: high
- **Finding**: render.sh already measures states below 500 px with Playwright's Chromium, so B-7106068f describes code that no longer exists. Resolve the item; no fix is needed.
- **Details**: The --dump-dom pass opens a host page holding an iframe of exactly WxH inside a window of at least 700 px. The probe reads `window.innerWidth` inside that frame and posts the result to the host. The browser was the Playwright cache's chromium-1259 (Chrome for Testing 160.0.8195.19), launched with run_browser's unchanged flags, `--headless=new --window-size=…` and the rest, as uid 1000, so without `--no-sandbox`.
- **Counter**: A Windows or macOS run of `render.sh --size 320x360` that exits 1 with "measured a … viewport" would bring the defect back on that platform. Only Linux was run here.
- **Impact on plan / report**: No change to render.sh is needed. The plan can close B-7106068f and, if it wants, drop the 500 px floor from fixtures and from D38.

- **Library/API or file**: claude/skills/ui-capture/scripts/render.sh:175 `driver_js` `report`
- **Source**: file:line read. The narrow runs passed without the flag.
- **Evidence-grade**: high
- **Finding**: `--allow-file-access-from-files`, which the backlog item expected the fix to need, is unnecessary.
- **Details**: The child sends `window.parent.postMessage(result, '*')`, and the host's `message` listener copies `geometry`, `viewport` and `error` onto its own `<html>` for --dump-dom. The host never reads across the frame boundary, so the opaque origin of a file:// page never blocks it.
- **Counter**: A Chromium build that refuses to load a file:// iframe inside a file:// top-level page would fail the probe with "returned nothing". The installed chromium-1259 does not.
- **Impact on plan / report**: Do not add the flag.

Coverage: read in full claude/skills/ui-capture/scripts/render.sh and backlog B-7106068f; ran `git log -S host_html` and `git show b123417c` on render.sh, and render.sh at four sizes, 200, 320, 480 and 500 px wide, in the scratchpad, checking PNG dimensions and geometry.json. Ruled out: the need for --allow-file-access-from-files (postMessage only), and chromium_headless_shell (render.sh's `chromium-[0-9]*` glob at :90 never picks it, so it was not tested). Not checked: Windows and macOS.
