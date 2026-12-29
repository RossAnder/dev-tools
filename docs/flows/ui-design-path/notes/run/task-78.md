Status: done — a closed box drawn over other lines in a terminal grid is no longer reported as broken borders

```toml run-note
files_touched = ["tomlctl/src/capture/grid.rs", "tomlctl/tests/capture_check.rs", "claude/skills/tomlctl/references/capture.md"]

[[deviations]]
what = "A mismatch is left alone at a closed box's plain sides too, not only at its corners, and only against a cell outside the box"
why = "A popup's top row directly under a pane's joint, or its side against a covered corner, is the same correct popup and was reported the same way"
means = "the finding's fix: skip when either character is a corner of a closed box"

[[provides]]
symbol = "closed_boxes"
path = "tomlctl/src/capture/grid.rs"
use = "find the boxes of a terminal grid whose four corners are right and joined"
changed = ""

[[provides]]
symbol = "check_borders"
path = "tomlctl/src/capture/grid.rs"
use = "report the border breaks of a terminal grid"
changed = "a line cut off by a closed box's corner or plain side is no longer a break"

[[reuse]]
need = "find closed boxes in a grid of characters"
found = ""
did = "new"

[[reuse]]
need = "the sides a box-drawing character reaches, and what a scrollbar draws"
found = "tomlctl/src/capture/grid.rs arms, is_scrollbar"
did = "called"

[[tangential]]
kind = "defect"
area = "tomlctl/src/capture/grid.rs"
summary = "A popup that is itself partly covered by a second popup is not a closed box, so where it cuts the lines under it is still reported as a border break"
why = "A correct grid of stacked dialogs can still fail the capture check"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 78"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^capture_check::grid_/)'"
result = "pass"
```

## What changed

- `tomlctl/src/capture/grid.rs`: `closed_boxes` finds each box with four right corners. Its upright sides must be unbroken but for a scrollbar, and its level sides may hold a title. `check_borders` skips a mismatch between such a box's corner or plain side and a cell outside the box.
- `tomlctl/tests/capture_check.rs`: five popup grids that must stay quiet, and two that must stay breaks: a box with a wrong corner over a line, and a rule that runs one cell past a joint in a box's side.
- `claude/skills/tomlctl/references/capture.md`: the Borders bullet says when a closed box is left alone.

## Choices

- Corners only, as the finding words it, was the narrower option. It would still report a popup's top row under a `┬`, or its side beside a covered `╮`, so plain sides are included.
- Joints in a box's side are still judged. `┤─` can be a popup's divider over a pane's line or a rule drawn one cell too long, and the grid does not say which, so it stays a break as before.
- One loss follows from the finding's own fix: a line that runs into or past the corner of a closed box (`╯─`) is no longer told, because a popup over that line looks the same.

The five grid tests passed. No outside value was needed.
