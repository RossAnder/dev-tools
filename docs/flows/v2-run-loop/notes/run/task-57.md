Status: done — geometry probe ignores overflow on non-replaced inline boxes and treats every containing-block trigger as an abs/fixed clip source

```toml run-note
files_touched = ["claude/skills/ui-capture/scripts/geometry-probe.js"]

[[checks]]
command = "node --check claude/skills/ui-capture/scripts/geometry-probe.js"
result = "pass"
```

## What changed

`geometry-probe.js`: the clip is only computed when overflow applies (display is not inline, or the tag is replaced). The absClip/fixedClip assignment now uses one test covering transform, perspective, filter, backdrop-filter, will-change naming transform/perspective/filter, and contain paint/layout/strict/content. The accept check is the gate's; the fixture pages were not rendered here.
