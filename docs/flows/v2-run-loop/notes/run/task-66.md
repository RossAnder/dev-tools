Status: done — screenshot pass now goes through a WxH iframe host page like the geometry pass

```toml run-note
files_touched = ["claude/skills/ui-capture/scripts/render.sh"]

[[checks]]
command = "bash -n claude/skills/ui-capture/scripts/render.sh"
result = "pass"
```

## What changed

render.sh: wrote a second host page (`shot_host`) beside the page via `host_html`, added it to the EXIT trap, and pointed the `--screenshot` browser run at it. Both passes now lay the page out in a WxH iframe at 0,0. The optional sub-500 self-test render was not added; no browser render was run here (the accept check is the gate's).
