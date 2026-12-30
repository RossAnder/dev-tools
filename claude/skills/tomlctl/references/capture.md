# tomlctl — capture reference

The `capture` group judges what a project's UI capture command wrote. It takes no `--slug`, reads no
flow store and writes nothing. What the command must write is owned by the
[`ui-capture`](../../ui-capture/SKILL.md) skill.

## Contents

- [`capture check`](#capture-check)
- [The report](#the-report)
- [Exit codes](#exit-codes)

## `capture check`

```bash
tomlctl capture check --dir <dir> --state <name> --must-fit <name> --against <dir>
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--dir` | path | The directory the capture command wrote its `--out` to; a relative path is taken from the repo root. | required |
| `--state` | name | A state that must be there; repeatable. Only these, and those of `--must-fit`, are judged. | every `<state>.png` and `<state>.txt` found |
| `--must-fit` | name | A state that must be there and must fit its window without scrolling, whatever `capture.json` says; repeatable. | none |
| `--against` | path | An earlier capture directory; the report then holds `unchanged`. A relative path is taken from the repo root. | none |

## The report

One object, which the global output options shape as a single object, so `--rows faults` turns one of
its lists into rows:

```json
{
  "ok": false,
  "states": 3,
  "faults": [{"state": "library-03", "kind": "size", "locator": "", "detail": "picture is 1280x720, declared 1280x800"}],
  "breaks": [{"state": "library-02", "kind": "overlap", "locator": "button.help", "detail": "covers td.price by 24x24"}],
  "evidence": [{"state": "", "kind": "not-read", "locator": "capture.json", "detail": "not there, so ..."}],
  "unchanged": ["library-01"]
}
```

`states` counts the states judged. `state` is empty when the whole capture is meant, and `locator`
when the whole state is. `unchanged` is there only with `--against`.

| List | Kind | Reported when |
|---|---|---|
| `faults` | `missing` | a named state has no picture and no grid, a picture has no key in `geometry.json`, the directory holds no state at all, or a `[[shapes]]` glob matches no fixture |
| `faults` | `unreadable` | a picture is not a PNG, a grid is not text, a JSON file or one of its values does not have the contract's shape, or `.claude/ui-capture.toml` or a file its `[[shapes]]` name cannot be used; `locator` names the file |
| `faults` | `size` | a picture's own width and height differ from `size`, or a grid's number of rows or the width of every one of its rows does |
| `faults` | `did-not-fit` | `content` is larger than `size`, for a state `capture.json` marks `must_fit` or `--must-fit` names |
| `faults` | `error-logged` | `errors` holds an entry |
| `faults` | `covered` | `covered` holds an entry |
| `faults` | `shape` | a fixture differs from the real data; `locator` is the fixture and the path inside it, `fixtures/rows.json: rows[1].title` |
| `breaks` | the entry's own kind | `geometry.json` holds an entry: `overflow`, `clipping`, `overlap` or `offscreen` |
| `breaks` | `row-width` | some rows of a grid, not all, are wider or narrower than `size` |
| `breaks` | `border` | a grid holds a gap one row high in a vertical border, or a line that runs into a box-drawing character that does not meet it |
| `evidence` | `alignment`, `truncated` | `capture.json` holds an entry under that key |
| `evidence` | `number-column` | a number in a grid ends one or two cells off the right edge three or more numbers near it share |
| `evidence` | `old-probe` | `probe` names an older version of the shipped web or QML script than the one this `tomlctl` knows |
| `evidence` | `faint-difference` | with `--against`, a picture differs from the earlier one in pixels nobody would see, and its state is `unchanged` ([Unchanged states](#unchanged-states)) |
| `evidence` | `not-read` | there is no `capture.json`, it has no key for the state, a state that must fit has no `content` to judge, the sample of real data a `[[shapes]]` entry names is not there, or the `geometry.json` of `--against` is unreadable |

A directory with no `capture.json` is never a fault for that alone. A directory of grids alone needs
no `geometry.json`; a grid that has a key there is read like a picture.

### Unchanged states

A state is `unchanged` when it looks the same in the `--against` directory: its grid holds the same
bytes there, its `geometry.json` value is equal, and its picture differs in nothing a person would see.
Only the states judged are compared. A state one side lacks, a picture neither side measured, or two
differing pictures of which one cannot be decoded, is not unchanged. `capture.json` is not compared.

A browser that draws a screen again can move a few pixels on rounded corners by a shade or two. Two
pictures of one size are taken as the same when all of this holds, a pixel's difference being that of
its most changed channel, in shades of 255:

- No more than 20 differing pixels touch each other, so one shade of a colour, a hairline or a text is
  a change.
- At most 8 pixels differ by more than 2 shades, so a corner radius or a character is a change.
- No pixel differs by more than 32 shades.

A state let through this way is told as `faint-difference` under `evidence`.

### Fixtures and real data

The `[[shapes]]` entries of `.claude/ui-capture.toml` pair fixtures with a sample of the real data;
[The declaration](../../ui-capture/SKILL.md#the-declaration) says how one is written. The check
compares each pair:

- A key the fixture lacks, a key the sample lacks and a value of another JSON type are each a fault,
  whichever states are judged. `null` on either side matches any type.
- Every element of a fixture's array is compared with the first of the sample's. The same difference in
  several elements is one fault, naming the first and counting the rest.
- Fixtures git ignores are not found. A sample that is not there is only told, since real data may be
  kept out of the repository.

### Grids

Rows and columns are counted from 1, and a column is a cell. A wide character, East Asian or emoji,
counts as two cells, so a capture command must not also write the blank cell a terminal buffer keeps
behind one.

- **Size.** `size` is read as columns and rows for a state with a grid and no picture. A state with both
  declares pixels, so its grid's size is not judged. When the number of rows is wrong, no single row is
  reported.
- **Borders.** A border that ends is left alone, as is a straight line that stops at the side of another
  (`│───│`), and a scrollbar's thumb or arrows drawn over a border. A closed box drawn over other lines, as
  a popup is, is left alone where its corners and plain sides hide the rest of a line. Closed means that
  its four corners are right and joined; a title in its top or bottom and a scrollbar in a side are fine.
- **Number columns.** Rows count as near while no empty row and no border row lies between them. A number
  that starts where every number of the column starts is not told, since the column may be aligned on the
  left (9, 10, 11, 12).

## Exit codes

- 0: `faults` and `breaks` are both empty, whatever `evidence` holds.
- 1: either holds an entry, with the report on stdout; or the call itself failed, such as on a
  directory that does not exist (`kind=not_found`), with nothing on stdout and the error on stderr.
