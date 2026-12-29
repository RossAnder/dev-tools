# tomlctl — design reference

The `design` group reads `.claude/design.toml`, where a project says which document holds its design
and how settled that design is. The file is written by hand in a design session, and a grade changes
only on the user's word: no verb writes it. It takes no `--slug`, and it has no `.sha256` sidecar.

## Contents

- [The file](#the-file)
- [`design show`](#design-show)
- [`design passages`](#design-passages)
- [The table of parts](#the-table-of-parts)
- [`design looks`](#design-looks)
- [`design check`](#design-check)

## The file

```toml
document = "docs/DESIGN.md"
grade = "forming"
graded_on = 2026-12-23
reason = "the shell is settled, the charts are not"
tokens = ["web/src/tokens.css"]
parts = ["web/src/shared/**/*.svelte"]
core = ["Look", "Layout"]
firm = ["Nothing scrolls sideways"]
also = ["docs/design/charts.md"]

[[area]]
name = "charts"
grade = "placeholder"
paths = ["web/src/charts/**"]
reason = "not looked at yet"
```

| Key | Required | Holds |
|---|---|---|
| `document` | yes | The design document. |
| `grade` | yes | `placeholder`, `forming` or `settled`. |
| `graded_on` | yes | The date the grade was given, without quotes. |
| `reason` | yes | Why it has that grade, in the user's words. |
| `tokens` | no | Files or globs where colours, sizes and the like are defined. |
| `parts` | no | Files or globs of the shared parts. |
| `core` | no | Passages every reader of the design reads. |
| `firm` | no | Passages that hold whatever the grade. |
| `also` | no | Further documents `core`, `firm` and an area's `passages` may name a passage of. |

An `[[area]]` is a part of the project graded apart:

| Key | Required | Holds |
|---|---|---|
| `name` | yes | What the area is called, unique in the file. |
| `grade`, `reason` | yes | As above, for the area. |
| `paths` | one of the two | Globs of the files in the area. |
| `passages` | one of the two | Passages of the document that are about the area. |

Paths and globs are repo-relative. In a glob `*` does not cross `/`, a leading `./` is ignored and case
is folded. A path may be written as it is, so `web/[slug]/a.css` names that file; see
[when a bracket needs an escape](owners.md#owners-add).

Every verb refuses the file with `kind=validation`, naming the key, on an unknown key, an unknown grade, a
required key that is missing or blank, a value of the wrong type, two areas of one name, an area with
neither `paths` nor `passages`, a glob that does not parse, and a path that is absolute, holds a `..`
segment or leads out of the repository through a link. A file that is not TOML fails with `kind=parse`.

## `design show`

```bash
tomlctl design show --path web/src/charts/Bars.svelte
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--path` | path | A repo-relative file, folder or glob to ask the grade of; repeatable. It need not exist. One outside the repository is refused. | none: the project's own grade |

```json
{
  "declared": true,
  "grade": "placeholder",
  "area": "charts",
  "reason": "not looked at yet",
  "declaration": {"document": "docs/DESIGN.md", "grade": "forming", "area": [{"name": "charts"}]}
}
```

`grade`, `area` and `reason` are what holds for the paths; `area` is `null` when that is the project's own
grade. `declaration` is the whole file under its own keys, shortened here, with an empty list for each
optional key left out.

One grade is given for all the paths together. The area with the longest glob matching any of them holds,
and the first in the file when two are equally long. A folder is in an area when everything beneath it is,
so a folder above an area keeps the project's grade. An area with `passages` alone never matches a path.

With no `.claude/design.toml` it prints `{"declared": false}` and exits 0.

## `design passages`

```bash
tomlctl design passages --core
tomlctl design passages --outline
tomlctl design passages --opens "Tables" --opens "Empty lists"
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--core` | — | Print the passages `core` names, before those of `--opens`. | off |
| `--opens` | text | Print the passage opening with these words; repeatable. | none |
| `--outline` | — | List every passage of every document by name. | off |

At least one flag is needed, and they combine. The documents are `document` and then each of `also`, any
Markdown file as it stands.

A passage starts at a heading, at a numbered item, or at a line opening in bold. It runs to the next start
of the same or a higher rank: headings by level, then numbered items, then bold openings. So an item ends the
bold passage before it, and a bold paragraph after an item belongs to the item. These are no starts:

- anything in front matter, a fenced block or an HTML comment
- a numbered item inside another list item, and a bullet, even one opening in bold
- a bold word a wrapped line happens to begin with: inside a paragraph, only a line after the end of a
  sentence counts
- an item that is only a link to a heading, as in a table of contents

A passage is named by its opening words, whole words only, ignoring case, Markdown marks and runs of space;
an item answers with or without its number. A name that opens nothing is refused with `kind=not_found`. One
that opens several is refused with `kind=validation` and the candidates, unless it is the whole heading, item
or bold opening of exactly one of them.

```json
{
  "passages": [
    {"document": "docs/DESIGN.md", "line": 12, "kind": "h2", "name": "Tables", "bytes": 640, "text": "## Tables\n..."}
  ],
  "outline": [
    {"document": "docs/DESIGN.md", "bytes": 98304, "passages": [{"kind": "item", "name": "3. Rows breathe.", "bytes": 910}]}
  ]
}
```

`passages` is there with `--core` or `--opens`, each passage once, and `outline` with `--outline`. `kind` is
`h1` to `h6`, `item` or `bold`. A printed `name` is cut to its first words and works as `--opens`. A document
with no start in it has an empty list in the outline; read the file itself.

A passage over 12 KB is cut: its `text` ends in a line saying so, `left_out` counts the bytes missing and
`inside` names the passages in it, to be read one by one.

With no `.claude/design.toml`, or with a document that is not there, it fails with `kind=not_found`.

## The table of parts

The passage of `document` headed "Choosing a part" says which shared part does which job:

```markdown
## Choosing a part

| Job | Part | Not for | Use instead |
|---|---|---|---|
| choose one of a few | `SegmentedControl` | more than five choices | `Select` |

Internal: `Backdrop`, `FocusTrap`
```

One row per job. A part is its file's stem in backticks, as `SegmentedControl` for
`SegmentedControl.svelte`. The optional `Internal:` line lists the parts no screen should pick.

## `design looks`

```bash
tomlctl design looks --path web/src/charts
```

Lists the literal colours, sizes and radii written outside the files matching `tokens` and `parts`: the places
that would not follow a new design. It is a report, so it exits 0 whatever it finds, and it blocks nothing.

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--path` | path | A repo-relative file, folder or glob to look in; repeatable. | none: the whole project but `.claude/` and `docs/flows/`, where flow records hold mocks |

```json
{
  "looks": [
    {"path": "web/src/charts/Bars.svelte", "line": 12, "kind": "class", "text": "text-[11px]"},
    {"path": "web/src/charts/Bars.svelte", "line": 40, "kind": "size", "text": "padding: 12px 8px"}
  ],
  "not_read": {".rs": 14},
  "warnings": []
}
```

| `kind` | Is |
|---|---|
| `colour` | a hex, `rgb`, `hsl` or `oklch` colour; in QML also `Qt.rgba`, `Qt.hsla` and `Qt.hsva` with plain numbers, and a colour name |
| `size` | a `px`, `rem` or `em` size on a font size, padding, margin or gap; in QML a number bound to `font.pixelSize` or `font.pointSize` |
| `radius` | the same on a radius |
| `class` | a utility class holding a colour or a size of its own, as `text-[11px]` or `bg-[#fff]` |

A declaration is one entry, at its first literal size. These are no looks:

- 0, `1px` and, in QML, 1
- a value built from a token, as `calc(var(--space) * 2)`, the fallback in `var(--ink, #fff)` included
- anything in a comment, and anything on a line carrying `design-ok`, which a comment gives with its reason

The search goes by pattern, so an empty list is no proof. It does not see a colour name outside QML, a bare
number in a JSX style object, or a size on any other property, `width` or a custom property among them.

Only `.css`, `.scss`, `.less`, `.svelte`, `.vue`, `.jsx`, `.tsx`, `.html`, `.astro` and `.qml` files that git
tracks or would track are read. With `--path`, `not_read` counts every other file under the paths by its ending,
`(none)` for a name without one: a terminal interface shows up there and has to be read by eye. Without
`--path` it is empty. `warnings` names a path that matches no file and a file that could not be read.

With no `.claude/design.toml` it fails with `kind=not_found`; a `--path` outside the repository is refused.

## `design check`

```bash
tomlctl design check
```

Prints `{"ok", "declared", "problems", "warnings"}`. Each problem holds `key`, the `area` whose key it is or `null`, the
`value` at fault and a `detail`:

| `key` | Reported when |
|---|---|
| `document`, `also` | the file is not there |
| `tokens` | the entry is no file on disk and, read as a glob, matches none |
| `paths` | an area's glob matches no file |
| `core`, `firm`, `passages` | the name opens no passage, or several; not looked at while a document is missing |
| `parts` | a file matching `parts` is in no row of the table nor on its `Internal:` line; a part in the table is no such file; a row names no part; or "Choosing a part" heads two passages or holds no table with the four columns |

`warnings` is a list of sentences and never changes the exit code. It says when the parts are not checked: the
document has no passage headed "Choosing a part", or the declaration has no `parts`.

Globs are matched against the files git tracks or would track, so one that names only ignored files matches
nothing. It exits 0 when `problems` is empty, which a project with no declaration also gives, and 1
otherwise, with the report on stdout. A refused file exits 1 with nothing on stdout.
