# tomlctl — owners reference

The `tomlctl owners` group and the store it writes: `.claude/owners.toml`, the project's record of
which file or directory holds the one implementation of a concern, so later work extends that
module rather than writing a second. A project without the file has no entries.

## Contents

- [Shared behaviour](#shared-behaviour)
- [`owners add`](#owners-add)
- [`owners remove`](#owners-remove)
- [`owners list`](#owners-list)
- [Store shape](#store-shape)
- [Writers and readers](#writers-and-readers)

## Shared behaviour

- **Fixed target.** Every verb resolves `.claude/owners.toml` under the repo root, never a path
  argument, and a write touches no other file.
- **Flags.** `owners list` carries the read bundle, `--verify-integrity` and `--strict-read`: a
  missing store lists as empty unless `--strict-read` asks for `kind=not_found`. The write verbs
  carry the shared write bundle: `--no-write-integrity`, `--strict-integrity`,
  `--verify-integrity`, `--allow-outside` and `--no-create`. The last two are accepted but inert,
  since the target always sits under `.claude/` and `owners add` always seeds a missing store. All
  take the global [output options](../SKILL.md#output-options).
- **All or nothing.** Each call is one write under the exclusive lock. A refused row or an unknown
  id fails the call with `kind=validation` and leaves the file untouched.

## `owners add`

Records one row or several, and prints `{"ok", "path", "added": [ids], "replaced": [ids]}`. A row
whose concern is already recorded, letter case and spacing aside, replaces that entry's `owner`,
`paths` and `source`; the entry keeps its `id`, its `added` date and its concern as first written.
An omitted `paths` clears the old globs; the [automatic writers](#writers-and-readers) only add to
them. An omitted `symbol` keeps the one recorded while `owner` names the same path, and drops it when
the path changes; to drop it alone, remove the entry and add it again.

```bash
tomlctl owners add --json '{"concern":"ISO date parsing","owner":"src/dates.rs","paths":["src/forms/**"]}'
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--json` | JSON \| `-` \| `@<path>` | One row as a JSON object, inline, from stdin or from a file. | required without `--ndjson` |
| `--ndjson` | `-` \| path \| `@<path>` | One row per line, or a `.toml` record file. Excludes `--json`. | none |

| Row key | Required | Holds |
|---|---|---|
| `concern` | yes | One line naming what is owned, such as `ISO date parsing`. |
| `owner` | yes | The repo-relative file, or a directory that owns every path beneath it. |
| `symbol` | no | One line naming the function, type or heading in the owner's file that answers the concern, such as `dates::parse_iso`. `owner` stays the path alone. |
| `paths` | no | Globs naming where the concern arises. `*` does not cross `/` and case is folded. A path may be written as it is, so `web/[slug]/a.css` names that file. An escape still works, as `[[]slug]` for `[slug]`, and is needed where a glob holds a literal `[`, `{`, `*` or `?` beside a wildcard, or where the path does not parse as a glob. |
| `source` | no | Where the entry came from. Defaults to `manual`. |

Refused: a `concern` or `symbol` that is blank or runs over one line, an `owner` that is absolute or
holds a `..` segment, a glob that does not parse, `id` and `added`, which the store assigns, any
other key, and two rows of one concern in one batch. The message says `owner row` and the key at fault, with the line number under `--ndjson`;
for two rows of one concern it names the concern alone.

## `owners remove`

Takes entries out and prints `{"ok", "path", "removed": [ids]}`. A removed id is never minted again.

```bash
tomlctl owners remove O3 O7
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| *(positional)* | id… | Entries to remove, comma- or space-separated. Duplicates collapse. | required |

The entries left are not validated, so a malformed row that makes the other verbs refuse the store
can be removed by its id.

## `owners list`

Prints `{"path", "owners"}`, each row holding `id`, `concern`, `owner`, `symbol` (`""` for none),
`paths`, `source`, `added` and `stale`, in store order. `owners` holds the rows the output options
act on, with `path` as the header.

`stale` is true when nothing exists at `owner`, or when a `symbol` is recorded and is not in the file
as a whole word. A qualified name such as `dates::parse_iso` is looked up by its last segment, and
one whose last segment is the file's own name without its extension is never stale. A symbol with a
space in it, as a heading has, is looked up whole. A symbol recorded on a folder is never looked up.

A store that is not valid TOML fails with `kind=parse`, and one with a malformed row with
`kind=validation`, naming the row and the key.

```bash
tomlctl owners list --touching src/forms/date_field.rs --template '{concern}: {owner} {symbol} (stale: {stale})'
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--touching` | path | Keep the entries whose `owner` is, holds or lies inside this repo-relative path, and those with a `paths` glob touching it. Repeatable; any may match. An absolute path or one with a `..` segment is refused. | every entry |

A file touches a `paths` glob only when the glob matches it; a folder also touches one that could
match something beneath it. [generated.md](generated.md#what-counts-as-an-input-edit) says how a path
is told to be a file or a folder.

## Store shape

```toml
schema_version = 1
last_updated = 2026-12-22
last_id = 1

[[owners]]
id = "O1"
concern = "ISO date parsing"
owner = "src/dates.rs"
symbol = "dates::parse_iso"
paths = ["src/forms/**"]
source = "manual"
added = 2026-12-22
```

`last_id` is the highest id number ever minted. `added` is the date the entry was first recorded. An
entry with no symbol has no `symbol` key.

## Writers and readers

Only tomlctl writes the store; `set` and `set-json` refuse it.

- **Writers:** these verbs, for a first entry or a correction; `review reconcile`, for a resolved
  finding that carries an owner; and `tasks update`, when it stamps the commit of a task whose file
  note declares one. When the concern is already recorded, the last two replace that entry's `owner`
  and `source`, keep every path it has, even when the owner changes, and add the paths it lacks.
  Only `owners add` takes a path away. `tasks update` also gives the entry a `symbol`, read from the
  task's latest attempt in the flow's plan store, as [`plan run notes`](plan-run.md#plan-run-notes)
  recorded it: that of the `[[provides]]` entry on the owner's file whose `owns` names the concern,
  letter case and spacing aside, or else of the only `[[provides]]` entry on that file. With neither,
  with a symbol the file does not hold, or with no plan store it can read, it gives none, which keeps
  a symbol already recorded on the same file, and the stamp succeeds all the same.
- **Readers:** the worker view (`plan view --for worker`), which prints the entries touching the
  task's files under `Owners` and, for a `lite` or `deep` task, the others under
  [`What you can use`](plan.md#plan-view), gathered by owner file for the five files closest to the
  task in telling words, each as close as its closest entry. A Markdown page is left out unless the
  task holds a file under the same top-level folder. No concern is cut: those that pass 200 characters
  carry on in a further entry for the same file. A last line counts the other files and gives the
  command that lists them. Both lists print `owner::symbol` while the owner's file holds the symbol,
  and the path alone otherwise, so under `What you can use` the concerns of one file with different
  symbols take an entry each. The planner reads the store too, when it writes task rows.
