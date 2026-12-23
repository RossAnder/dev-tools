Status: done — `tomlctl capture check` reads each text grid for its size, broken borders, rows of the wrong width and numbers off their column.

```toml run-note
files_touched = [
  "tomlctl/src/capture/grid.rs",
  "tomlctl/src/capture/mod.rs",
  "tomlctl/tests/capture_check.rs",
  "claude/skills/tomlctl/references/capture.md",
]

[[deviations]]
what = "A straight line that stops at the side of a perpendicular straight line (`│───│`) is not a border break, though read strictly the two characters do not meet."
why = "It is a line that ends, which the constraint leaves alone. Terminal UIs draw rules this way without tees, and a glimpse test expects `│─▶`. The cost: a corner replaced by a plain `│` goes unreported on that side."
means = "the `border` rule of design/capture-report.md, read strictly"

[[deviations]]
what = "A block element or an up or down arrow between two vertical borders is not a gap."
why = "A scrollbar drawn over a border puts its thumb and end arrows there, and a one-row thumb would be reported as a broken border. The cost: a stray block or arrow that really breaks a border goes unreported."
means = "the `border` rule of design/capture-report.md, read strictly"

[[deviations]]
what = "A number is not told as off its column when every number of the column starts at the same cell as it does, or when its row already has a number in that column."
why = "9 above 10, 11 and 12 is an ordinary left-aligned column, and a second number in a row belongs to another column. The cost: a short number wrongly aligned left under numbers that all have one width goes untold."
means = "the `number-column` rule of design/capture-report.md, read strictly"

[[deviations]]
what = "When a grid's number of rows is wrong, only the size fault is reported and no single row's width."
why = "The spec leaves this open. A capture of the wrong height is a fault of the capture, to be taken again before its rows are handed to a builder as breaks."
means = "none suggested; a choice the spec leaves open"

[[deviations]]
what = "A grid captured beside a picture of the same state has no size check."
why = "`size` is one pair, and beside a picture it is in pixels."
means = "none suggested; a choice the spec leaves open"

[[tangential]]
kind = "defect"
area = "claude/skills/ui-capture/SKILL.md"
summary = "The terminal paragraph tells a project to write the buffer's symbols out row by row. A terminal buffer that keeps a blank cell behind a wide character would then give a row one cell too long."
why = "The grid check counts a wide character as two cells, so such a capture would report a false `row-width` break and possibly a false `border` break. The buffer behaviour is from memory and was not checked against ratatui here."
proposal = "Say there that the cell a wide character covers is skipped; references/capture.md of the tomlctl skill already says so."

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 6"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^capture_check::/)'"
result = "pass"

[[sources]]
url = "https://www.unicode.org/Public/16.0.0/ucd/emoji/emoji-data.txt"
query = ""
claim = "The characters that are emoji by default are all East Asian Wide except the flag letters 1F1E6..1F1FF."
how_verified = "The wide ranges were computed from Python's unicodedata 16.0.0 (east_asian_width W or F). The first 90 Emoji_Presentation lines of the file, up to 1F414, were read against them; the rest were not read."
fetched_at = 2026-12-23
version = "Unicode 16.0"
```

## What changed

- `tomlctl/src/capture/grid.rs` (new): splits each row into cells and judges size, borders and number columns. It holds
  the table of which sides each box-drawing character reaches and the tables of wide and zero-width characters.
- `tomlctl/src/capture/mod.rs`: keeps the grid's text once read and passes it on, with the declared size when the state
  has no picture.
- `tomlctl/tests/capture_check.rs`: the `grid_` and `width_` tests. Over the nine shipped grids: one break (tui-07, row 6,
  column 80), one evidence line (tui-02, row 7), nothing for the others. A comment there says why tui-05 and tui-09 pass.
- `claude/skills/tomlctl/references/capture.md`: the new kinds and a section on grids.

## For the work that builds on this

- Without a `size` in `capture.json`, borders and number columns are still judged and the size is not.
- A gap two or more rows high in a border is not reported, as the rule looks only at the cells directly above and below.
- A capture that trims trailing spaces gives `row-width` breaks: the contract is a full cell grid.
- Zero-width marks are listed for the common scripts only, so a grid in another script may count a mark as a cell.
- The interface contract's own check was not run: it was not among this task's checks, and `fixtures/capture.sh` does not
  write `capture.json` yet.
