# tomlctl — plan surface reference

The three `plan surface` verbs over a milestone's surfaces, the screens, panels or pages it builds or
reshapes: `plan surface set` (add or replace), `plan surface list` and `plan surface remove`. Each takes
the required `--slug`; the two writing verbs take the write bundle described in [plan.md](plan.md) and
`list` the read bundle. [`plan page`](#plan-page), which shows the surfaces to the user, is here too. The rest of a milestone is [plan-milestone.md](plan-milestone.md)'s, and where
the table sits in `tasks.toml` is [tasks-store.md](tasks-store.md)'s.

## Contents

- [A surface](#a-surface)
- [`plan surface set`](#plan-surface-set)
- [`plan surface list`](#plan-surface-list)
- [`plan surface remove`](#plan-surface-remove)
- [`plan page`](#plan-page)

## A surface

One `[[milestones.surfaces]]` entry. A key that holds nothing is not stored, and `set` refuses an
unknown key at any level.

| Key | Value | Meaning |
|---|---|---|
| `id` | name | The surface, unique in its milestone: lowercase letters, digits and `-`, starting with a letter or digit, at most 64 characters. Two surfaces, in one milestone or in two, may not have one path for their [critic's notes](plan-critique.md#the-critics-note): the `<milestone>-<id>` of one may not equal that of the other, nor that followed by `-change` or `-after`. So `cart` and `cart-change` clash in one milestone, and surface `list` of milestone `A-x` clashes with `x-list` of `A`. The row that builds it names it with the spec key `surface`. Required. |
| `job` | text | What a person does on it, in one line. Required. |
| `replaces` | boolean | `true` when it reshapes a surface the project already has. |
| `paths` | list | The repo-relative files or globs that hold it. |
| `direction` | path | The repo-relative picture of the direction chosen for it. |
| `patch` | path | The repo-relative patch that draws that direction. |
| `passages` | list | The opening words of the design document's passages it is held to, as [`design passages --opens`](design.md#design-passages) takes them. |
| `states` | list | What is captured of it: `name` (the rule of `id`) and `shows` (what the capture shows), both required, and the optional `size` (`<width>x<height>`, such as `1280x800`), `theme` (letters, digits, `-` and `_`) and `must_fit` (`true` when nothing may run past the window). |
| `must_haves` | list | What it may not lose: `text`, and `by`, which is `user` for the user's own and `drafter` for a proposed one. |
| `parts` | list | What it is made of: `use` (the need), `part` (the component), `how` (`reused`, `extended` or `new`) and the optional `why`. |

A state is captured as `<name>`, or as `<name>+<theme>` when its theme is not the first of `themes` in
`.claude/ui-capture.toml`. So a milestone holds each
`name` and `theme` pair once, and a `name` is on one surface only. Two pairs that config gives one
name are `plan/surface-state-shared` in [`plan check`](plan-check.md).

**Surfaces or capture states, never both.** `set` refuses a milestone holding `ui_states`,
`ui_controls` or `ui_describe`, which `plan milestone update --clear-ui` empties, and `plan milestone
update` refuses `--ui-state`, `--ui-control` and `--ui-describe` on a milestone holding surfaces.

**After a review.** The plan digest covers a milestone's surfaces, so a surface added, changed or
taken out after a plan review, the last one included, puts `milestone:<id>.surfaces` in that review's
`review_delta`. One change does not show there: a row's spec key `surface`. A review edit cannot
rewrite a surface.

## `plan surface set`

Writes each surface whole: one whose `id` the milestone already holds is replaced, keeping its place,
and any key the row leaves out is gone. All or nothing. To change one key, take the row `list` prints,
edit it and give it back.

```bash
tomlctl plan surface set --slug <slug> --ndjson <src> [--reason '<text>']
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--ndjson` | source | One surface per line, in the keys above plus its `milestone`; `-` reads stdin, anything else a file (a `.toml` path is a [record file](write.md)). A surface given twice is refused. | required |
| `--reason` | text | Why the surfaces change. An audited store requires it, and gets one `[[changes]]` row per changed milestone, `ref = "milestone:<id>"` and `field = "surfaces"`, with `old` and `new` the whole list as compact JSON. | none |

```json
{"milestone":"B","id":"library","job":"find one book among many and open it","paths":["web/src/library/**"],"states":[{"name":"library-02","shows":"four hundred books","size":"1280x800","theme":"light"}],"must_haves":[{"text":"the title stays readable at every width","by":"user"}],"parts":[{"use":"choose one of a few filters","part":"SegmentedControl","how":"reused","why":"the document names it for this use"}]}
```

An unknown milestone is `kind=not_found`; a dropped one, and any broken rule above, is
`kind=validation`. Prints `{"ok":true,"surfaces":[{"milestone":"B","id":"library","created":true}]}`,
`created` being `false` for a replaced surface.

## `plan surface list`

Prints an array with one row per surface, in store order: its `milestone`, then the keys above that
hold something.

```bash
tomlctl plan surface list --slug <slug> [--milestone <id>]
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--milestone` | id | Only this milestone's surfaces; an unknown id is `kind=not_found`. | every milestone |

## `plan surface remove`

Takes surfaces out of one milestone, all or nothing; an id it does not hold is `kind=not_found`.

```bash
tomlctl plan surface remove <id>... --slug <slug> --milestone <id> [--reason '<text>']
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `<id>` | ids, repeatable or comma-separated | The surfaces to take out. | required |
| `--milestone` | id | The milestone holding them. | required |
| `--reason` | text | Why they go; required on an audited store, which gets the `[[changes]]` row `set` writes. | none |

Prints `{"ok":true,"milestone":"B","removed":["library"]}`.

## `plan page`

Writes `.implement-runs/<slug>/pages/<milestone>-<kind>.html`, replacing the one there: one file with its
pictures inside it, which loads nothing and is never committed. Open it from its local path. It takes
the read bundle.

```bash
tomlctl plan page --slug <slug> --milestone <id> --kind <kind>
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--milestone` | id | The milestone whose surfaces are shown, one section each. One with no surface is `kind=validation`. | required |
| `--kind` | `directions` or `finished` | Which page; anything else is `kind=validation`. | required |

- **`directions`** gives the job, the must-haves with the drafter's marked, the table of parts and the
  critic's word on each direction, then every state with today's screen and each direction side by side.
  `kind=not_found` when no surface has a direction with a capture.
- **`finished`** gives the critic's word, what still blocks, every state of `final/` beside `before/`, the
  builder's departures, each new part or pattern beside the design document's row for the same job, each
  part the critic calls other than right with the builder's answer, and the
  [looks outside the tokens](design.md#design-looks) in the surface's `paths`. `kind=not_found` when a
  surface has no capture in `final/`. A surface whose old screen the user kept is one line.

The critic's word is that of the round that landed, and the page names each state whose picture has
changed since. Departures and new patterns come from the recorded attempts, so run `plan run notes`
first; the builder's answer on a part is each departure that names the part. When no row of the
document's table has a new part's very job, the page shows the closest by shared words and says so.

A surface with an [`other_version`](plan-next.md#the-version-that-landed) shows, in every state, the old
screen where there is one, "the version in place" and "the other version", in that order. The first is
the capture in `final/`, the second that of its own round.

- One sentence ahead of the pictures says which of the two the critic prefers, that it sees no clear
  difference, or that it did not compare them, and that the choice is the user's. It goes by the `against`
  of round 2, whichever version is in place, and round 2's reasons stand beside each state.
- What the critic calls dull, particular or a wrong part is told of each version by its name.
- Departures, new patterns and looks outside the tokens are those of the version in place. After an
  `other-version` answer the first two come from the look that gave it, and from the notes of any later
  change.

Prints `{"ok":true,"kind":"finished","milestone":"B","path":".implement-runs/<slug>/pages/B-finished.html","surfaces":["library"]}`.
