Status: done — both geometry scripts carry one block of shared measuring rules that the parity check compares, and what they report is unchanged

```toml run-note
files_touched = [
  "claude/skills/ui-capture/scripts/geometry-probe.js",
  "claude/skills/ui-capture/scripts/geometry-walker.js",
  "scripts/shared-blocks.toml",
]

[[deviations]]
what = "In the probe the block stands at column zero with four-space bodies, inside the function that wraps the rest of the script at two spaces"
why = "The lines must be byte-identical and the walker has no wrapper. Placed outside the wrapper, the helpers would become globals of the page under capture; re-indenting the walker instead would have changed all of it"
means = "none suggested; a choice the spec leaves open"

[[deviations]]
what = "The block also holds the assembly of the capture.json object and the wording of the shared details, beside the thresholds, box arithmetic and stray rules"
why = "Both were the same code on both stacks. The words for the window differ, so each script passes its own"
means = "none suggested; a choice the spec leaves open"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 37"
result = "pass"
```

## What changed

- `geometry-probe.js`: carries the `ui-geometry-rules` block. Its own tests are written once: `whollyOut` for a box out of the window, `pastWindow` for how far a side is out, and `hasGround`, which `isPaintedBox` now calls. `intersect` is gone; the block's `crossing` does its work.
- `geometry-walker.js`: carries the same block and calls it for stray blocks and numbers, fault wording and the report.
- `shared-blocks.toml`: lists the block with its two carriers.

`PROBE_VERSION` and `WALKER_VERSION` are unchanged.

## Evidence

The scripts before and after the change were run side by side from the scratch directory:

- Web: all 37 fault pages rendered through `render.sh`. Every `geometry.json` and `capture.json` is identical, details included.
- QML: the fault tests passed with both walkers, and the 24 full results they produced are identical.

The one permitted difference, an empty element with `background-clip: text` no longer counting as a painted box, is met by none of the fault pages, so it is untested.

`fixtures/self-test.sh` itself was left to the gate.
