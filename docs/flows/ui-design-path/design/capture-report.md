# The capture report

What a capture run writes, and what `tomlctl capture check` makes of it. The web probe, the QML walker and the
terminal check all write these shapes, so one reader serves every stack.

## Files

A run writes under its `--out` directory:

- `<state>.png` or `<state>.txt`, as today;
- `geometry.json`, as today: state name to an array of `{kind, locator, detail}`, `kind` one of `overflow`,
  `clipping`, `overlap`, `offscreen`. No other kind and no other key is ever added, since `/review` reports each entry
  as a defect;
- `capture.json`, new: state name to one object holding everything else that was measured.

A capture at a size other than the declared one is named `<state>@<width>x<height>` in all three, and one in a theme
other than the project's first `<state>+<theme>`; with both, the theme comes first. The command takes these through two
optional flags, each declared in `.claude/ui-capture.toml`: `sizes = true` says it knows `--size <width>x<height>`, and
`themes = ["light", "dark"]` says it knows `--theme <name>`, the first being what it captures without the flag. Either
flag applies to every state the call asks for. No state is captured in every theme by itself: a surface names the theme
of each state it wants.

## capture.json

```json
{
  "library-02": {
    "size": [1280, 800],
    "content": [1280, 1432],
    "must_fit": false,
    "theme": "light",
    "errors": ["TypeError: rows is undefined"],
    "covered": [{"locator": "button.help", "detail": "covers text of td.price by 24x24"}],
    "alignment": [{"locator": "ul > li:nth-child(3)", "detail": "left edge 7 px off its 4 peers"}],
    "truncated": [{"locator": "td.title", "detail": "shortened with an ellipsis"}],
    "probe": "web-3"
  }
}
```

| Key | Holds |
|---|---|
| `size` | The width and height of the window the state was declared at, in pixels, or columns and rows for a grid |
| `content` | The width and height the content wanted, the tallest inner scroller included |
| `must_fit` | Whether the state is meant to fit its window without scrolling; absent reads as `false` |
| `theme` | The theme it was captured in; absent where the project has one theme |
| `errors` | Every error logged while the state was reached |
| `covered` | A fixed or absolute box lying over other content and carrying no overlay mark |
| `alignment` | One block off the left edge its three or more stacked peers share, or a number off its column |
| `truncated` | Text the stack shortened itself, with an ellipsis |
| `probe` | The script that measured and its version, `web-<n>` or `qml-<n>`, so a stale copy in a project shows; a grid has none |

Every key but `size`, and `probe` on an image state, may be left out when there is nothing to say. A capture command that writes no
`capture.json` still meets the contract of today: the check then says what it could not judge, and faults nothing for
the missing file.

**Overlay mark.** A deliberate overlay carries `data-capture-overlay` on the web and a truthy `captureOverlay` property
in QML. A marked item, and everything in it, is left out of overlap and `covered`.

## What the check reports

`tomlctl capture check --dir <dir>` prints one object and exits 1 when `faults` or `breaks` holds anything:

| Key | Holds |
|---|---|
| `faults` | What is wrong with the capture itself: `missing`, `unreadable`, `size`, `did-not-fit`, `error-logged`, `covered`, `shape` |
| `breaks` | What is wrong with the screen: every `geometry.json` entry under its own kind, and for a grid `border` and `row-width` |
| `evidence` | What is only told: `alignment`, `truncated`, `number-column`, `old-probe` for a script older than the shipped one, and `not-read` for a file that was not there to read |
| `unchanged` | With `--against <dir>`, the names of the states whose picture or grid and whose geometry are the same as there |

Each entry of the first three has the same four keys, `locator` empty when the whole state is meant:

```json
{
  "ok": false,
  "states": 3,
  "faults": [{"state": "library-03", "kind": "size", "locator": "", "detail": "picture is 1280x720, declared 1280x800"}],
  "breaks": [{"state": "tui-07", "kind": "border", "locator": "row 6, column 80", "detail": "`a` where the rows above and below hold a border"}],
  "evidence": [{"state": "tui-02", "kind": "number-column", "locator": "row 7", "detail": "ends 1 cell right of its column"}],
  "unchanged": ["library-01"]
}
```

- `size` compares the PNG's own width and height with `size`. For a grid it is a fault when the number of rows differs,
  or when every row's width differs; when only some rows differ, each is a `row-width` break of the screen.
- `border` is a cell that holds no box-drawing character while the cells directly above and below it in the same column
  both hold a vertical one, or a box-drawing character whose neighbour is one that does not meet it. A border that just
  ends is left alone.
- `number-column` is a number whose right edge is one or two cells off the right edge that at least three numbers share,
  on rows with no empty or border row between them and it. A number further off belongs to another column.
- `did-not-fit` is reported only for a state with `must_fit = true` in `capture.json`, or one named by `--must-fit <state>`,
  which a caller passes for each state its surface marks so.
- `shape` compares a fixture with a sample of the real data, for each `[[shapes]]` entry of `.claude/ui-capture.toml`:
  a key missing, a key the real data lacks, or a value of another JSON type.
- A wide character counts as two cells.

A fault that comes from the capture command, its fixtures or its declared size goes to whoever owns that command, and is
never handed to a builder. `did-not-fit`, `error-logged` and `covered` that the surface's own code causes are the
builder's to correct before the critic is called.
