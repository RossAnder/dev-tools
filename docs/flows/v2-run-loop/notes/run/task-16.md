Status: done — render.sh's geometry pass now runs inside a WxH iframe on a host page, so states narrower than 500 px get a report

```toml run-note
files_touched = ["claude/skills/ui-capture/scripts/render.sh"]

[[deviations]]
what = "Kept a single check that the probe's measured viewport equals WxH, dying with a new message naming the measured size, in place of the removed widening loop and its die"
why = "The iframe should always give exactly WxH; a mismatch would mean the report describes a different layout than the PNG, so failing loudly keeps the report truthful. Alternative weighed: no check at all, which would silently accept a wrong-size layout."
means = ""

[[deviations]]
what = "The host page is written beside the page (.ui-capture-<pid>-host.html, removed by the EXIT trap) rather than in the temp work dir; window is max(W,500)+200 by H+200"
why = "Keeps host and wrapper in the same file:// directory, the arrangement the detail measured, and the margin keeps the frame fully on screen so it is not throttled as offscreen"
means = ""

[[checks]]
command = "bash -n claude/skills/ui-capture/scripts/render.sh"
result = "pass"

[[checks]]
command = "bash claude/skills/ui-capture/scripts/render.sh --size 320x360 claude/skills/ui-capture/fixtures/web/panel.html <scratch> narrow (then 480x400 and 1280x800 into the same scratch dir)"
result = "pass"

[[checks]]
command = "bash -c 'd=$(mktemp -d) && bash claude/skills/ui-capture/scripts/render.sh --size 320x360 claude/skills/ui-capture/fixtures/web/panel.html \"$d\" narrow && grep -q narrow \"$d/geometry.json\"'"
result = "not-run"

[[checks]]
command = "bash claude/skills/ui-capture/scripts/render.sh --self-test"
result = "not-run"
```

## What changed

`claude/skills/ui-capture/scripts/render.sh`:

- `driver_js`: the result (geometry plus measured viewport, or an error) goes through a `report` helper that still sets the attributes on the page's own `<html>` and, when framed, posts `{uiCapture: 1, ...}` to `window.parent` with `postMessage(..., '*')`.
- New `host_html W H src`: a host page with no margins, a message listener that copies `geometry`, `viewport` and `error` onto its own `<html>` as `data-ui-capture-*` attributes, and one borderless iframe of exactly WxH loading the probe-injected wrapper. The src URL is attribute-escaped.
- The `--dump-dom` pass loads the host page once, in a window of max(W, 500) + 200 by H + 200. The three-attempt widening loop and its "could not size the probe's viewport" die are gone; the pass dies instead when the measured viewport is not exactly WxH.
- The PNG pass is unchanged (top-level, window WxH).

Both accept checks are marked `Run by: gate`, so I did not run them. My own sanity run on the fixture at 320x360, 480x400 and 1280x800, into the session scratchpad, exited 0 each time. Each run passed the exact-viewport check and merged its key into one `geometry.json`, which means the iframe gave the child exactly WxH, below 500 px too. The temporary host and wrapper files were removed afterwards. The self-test was not run. Sibling task 15 edits `geometry-probe.js` at the same time, and my runs used whatever state it was in then.
