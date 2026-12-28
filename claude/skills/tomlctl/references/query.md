# tomlctl — query reference

The read-only half of the tomlctl surface: `get` / `parse` / `validate`, and the full
`items list` query surface — filters, projection, shaping, aggregation, output shapes —
plus `items get` and the tree-walking `sweep`. Nothing here writes to disk or touches a
sidecar; the mutating verbs live in [write.md](write.md).

## Contents

- [Read operations](#read-operations)
  - [Strict reads (`--strict-read`)](#strict-reads---strict-read)
- [Query `items` (full query surface)](#query-items-full-query-surface)
  - [Filters (all repeatable, all AND-combined)](#filters-all-repeatable-all-and-combined)
  - [Projection (mutually exclusive within this group)](#projection-mutually-exclusive-within-this-group)
  - [Shaping](#shaping)
  - [Aggregation (short-circuits projection / group-by)](#aggregation-short-circuits-projection--group-by)
  - [Output shapes (`--raw` / `--lines` / `--ndjson`)](#output-shapes---raw----lines----ndjson)
  - [Single-item fetch](#single-item-fetch)
- [Sweep](#sweep)
  - [Sweep the tree for patterns](#sweep-the-tree-for-patterns)

## Read operations

All read commands print JSON on stdout by default.

> **There is no `--format` / `--output` flag.** JSON is the only structured output. Every command takes the global [output options](../SKILL.md#output-options): `--get <path>` for bare values, `--select` / `--lines` for a compact projection, `--template` for one text line per row, `-q` for silence. The compact table an agent reaches for is `--select <fields> --lines`: one self-describing object per line, immune to a `|` or tab inside a summary — which a `--template` line joining fields with a delimiter is not, so keep `--template` for text a human or a shell reads. Do **not** invent `--format json`; it errors with `error: unexpected argument '--format' found` and a `Usage:` line for the subcommand, which names the flag to drop. Swallowing that (`2>/dev/null`) throws the diagnosis away and leaves the verification silently producing nothing.

```bash
# Omit the dotted path to read the whole document
tomlctl get .claude/flows/auth-overhaul/context.toml
tomlctl get .claude/flows/auth-overhaul/context.toml tasks.completed
tomlctl get .claude/flows/auth-overhaul/context.toml status --raw          # → review
tomlctl get .claude/flows/auth-overhaul/context.toml tasks.completed --raw # → 4
tomlctl validate .claude/flows/auth-overhaul/context.toml                  # exit 0 on valid TOML
```

#### `get`

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--raw` | — | Emit a bare scalar — no JSON quotes, no braces — that pipes straight into bash. Requires a scalar target: a table or array errors `--raw requires a scalar target (string\|number\|bool); got {table\|array}`; for an array, drop `--raw` or index one element (`scope.0`). | off |

TOML dates render as ISO-8601 strings in the JSON output (and as the ISO string in `--raw`).

`validate` takes no flag of its own. `tomlctl parse <file>` remains accepted as a deprecated alias for `tomlctl get <file>` (no
path argument) and likewise takes no flag of its own; `read` is a hidden alias for `parse`,
kept so the guess resolves. Prefer `tomlctl get <file>` in new docs and recipes.

`get`, `validate`, `parse` and the `items` query verbs carry the shared read bundle —
`--verify-integrity`, `--strict-read` (below) and `--error-format text|json` — which their
flag tables omit; `sweep` states its own exceptions.

### Strict reads (`--strict-read`)

Most read subcommands (`get`, `parse`, `validate`, `items list`, `items get`, the `tasks` reads) error on a missing file with `kind=not_found`, and `--strict-read` changes nothing there. A few read a missing store as empty instead: the `backlog` read verbs, `inputs list` and `owners list` answer an empty store, `agents list` prints `[]` and `review stats` reports no stores.

Pass `--strict-read` to one of those when an agent needs to distinguish "no matches in an existing store" from "store does not exist" — e.g. when a flow expects a file to have been bootstrapped before proceeding:

```bash
# Errors with kind=not_found if the backlog hasn't been created yet.
tomlctl backlog list --open --strict-read
```

`--strict-read` fires **before** `--verify-integrity`: a missing file under both flags yields `kind=not_found`, not `kind=integrity`. Zero-byte files are treated as a minimal valid doc in both modes; malformed TOML errors `kind=parse` in both modes.

## Query `items` (full query surface)

`tomlctl items list <file>` is the one-stop query tool for `[[items]]` (and any other array-of-tables via `--array <name>`). Every flag below is additive; omit any flag and it contributes nothing. Filters AND-combine; projections, shaping, and aggregation apply after filtering.

`tasks list` and `backlog list` carry the same query options — every flag below except
`--array` and the legacy shortcuts; their own flags are in [tasks.md](tasks.md) and
[backlog.md](backlog.md).

### Filters (all repeatable, all AND-combined)

#### `items list`

| Flag | Example | Meaning |
|---|---|---|
| `--array` | `--array milestones` | Array-of-tables to query. Default `items`. |
| `--where` | `--where status=open` | Field equals value (exact match). |
| `--where-not` | `--where-not status=fixed` | Field does not equal value. |
| `--where-in` | `--where-in status=open,deferred,wontfix` | Field in comma-separated set. |
| `--where-has` | `--where-has defer_reason` | Field present and non-empty. |
| `--where-missing` | `--where-missing resolution` | Field absent or empty. |
| `--where-gt` / `--where-gte` | `--where-gte created=@date:2026-04-01` | Field `>` / `>=` value. |
| `--where-lt` / `--where-lte` | `--where-lt line=@int:100` | Field `<` / `<=` value. |
| `--where-contains` | `--where-contains summary=allocation` | Field string contains substring. |
| `--where-prefix` | `--where-prefix id=R2` | Field string starts with. |
| `--where-suffix` | `--where-suffix file=.rs` | Field string ends with. |
| `--where-regex` | `--where-regex symbol='^old::'` | Caller-supplied regex; does NOT auto-anchor. `(?i)`, `\d`, `\w`, `\s` and `\b` compile with Unicode semantics; `\p{..}` classes are refused. Unicode `\w` / `\W` repeated above about 20 times (`\w{21}`) exceeds the compile-size limit: write `(?-u:\w)`. `sweep -e` shares the engine. |
| `--grep` | `--grep 'race.*lock'` | Case-insensitive regex (compiled with `(?i)` prepended; same syntax, 512-byte cap and `\p{..}` refusal as `--where-regex`). Matches when ANY field of the default set matches; an array field matches when any element does. ANDs with every `--where*`. Defaults: `items list` `summary`, `description`, `file`, `symbol`; `backlog list` `summary`, `area`, `tags` and every prose field (`problem`, `proposal`, `value`, `settled_by`, `waits_on`, `park_reason`, `dismiss_reason`, `resolution`, `reopen_rationale`); `tasks list` `title`, `ref`, `action`, `detail`, `files`. |
| `--grep-field` | `--grep-field summary` | Repeatable; replaces the default field set of `--grep`. Requires `--grep`. |
| `--status` | `--status open` | Legacy shortcut for `--where status=<v>`; prefer `--where` in anything new. |
| `--category` | `--category security` | Legacy shortcut for `--where category=<v>`. |
| `--file` | `--file src/a.rs` | Legacy shortcut for `--where file=<p>`. |

**Typed RHS.** All `KEY=VAL` right-hand sides accept an optional `@type:` prefix to disambiguate native TOML types from string literals: `@date:`, `@datetime:`, `@int:`, `@float:`, `@bool:`, `@string:` / `@str:`. With no prefix the RHS is string, coerced to the field's native type when the field is typed.

**Same-day dates.** A bare-date RHS (a date with no time) matches a datetime field by its date, for equality and ordering alike, so `--where created=2026-10-29` matches every row stamped that day, `--where-gt created=2026-10-29` excludes them and `--where-lte created=2026-10-29` includes them. This applies only to the list verbs' TOML engine, not to JSON row reports, where a date stays a plain string.

Two datetimes that both carry an offset compare as instants, so `Z`, `+00:00` and `+01:00` spellings of one moment are equal.

```bash
tomlctl items list ledger.toml --where created=2026-10-29 --count
```

**Array fields.** A field whose value is an array matches element by element, the way a
backlog `tags` filter always has:

| Predicate | Matches when |
|---|---|
| `--where k=v` | any element equals `v` (typed, as for a scalar) |
| `--where-not k=v` | no element equals `v` |
| `--where-in` | any element is in the set |
| `--where-contains`, `--where-prefix`, `--where-suffix`, `--where-regex` | any string element matches |
| `--where-gt`, `--where-gte`, `--where-lt`, `--where-lte` | any element compares |
| `--where-has` / `--where-missing` | unchanged: the array is non-empty / absent or empty |

**Dotted keys.** A key the row does not hold flat, but which contains `.`, is read as a
dotted path into a nested table: `--where meta.owner=ann`.

```bash
tomlctl tasks list --slug auth-overhaul --where files=src/auth.rs --get id     # rows whose files[] hold the path
tomlctl items list ledger.toml --where-in tags=perf,io --select id,tags --lines
tomlctl items list ledger.toml --where-not tags=docs --count
```

The `--where` family is also a global [output option](../SKILL.md#output-options): the same
predicates, with the same array and dotted-key semantics, filter the rows of every other row
report, and of a single object's array re-rooted with `--rows`.

### Projection (mutually exclusive within this group)

#### `items list`

| Flag | Value | Meaning |
|---|---|---|
| `--select` | `P1,P2,...` | Keep only these paths per item. Global (see [output options](../SKILL.md#output-options)): a dotted path such as `gate_probes.0.gate` keys its value by the path string, and a path that no item in the array holds is a `kind=validation` error listing the fields that exist — even when the filters leave no row, because the check runs against every item before filtering. A key missing from only some items is omitted from those. |
| `--exclude` | `F1,F2,...` | Drop these keys per item. |
| `--pluck` | `FIELD` | Flat array of one field's values, e.g. `["R3","R7","R22"]`. |

`--select` + `--exclude`, `--select` + `--pluck`, and `--exclude` + `--pluck` are rejected.

The global `--get <path>` and `--template <T>` also work on a list, one line per item: `--where status=open --get id` prints `R1`, `R3`, … one per line, unquoted.

### Shaping

#### `items list`

| Flag | Value | Meaning |
|---|---|---|
| `--sort-by` | `FIELD[:asc\|desc]`, repeatable | Sort ascending unless `:desc`; each repeat is a tiebreaker, e.g. `--sort-by severity:desc --sort-by created:asc`. |
| `--limit` | `N` | Return at most N items. Global; on a list it is applied by the query engine after sorting, and when it cuts rows the output reports `limited` (see [output shapes](#output-shapes---raw----lines----ndjson)). |
| `--offset` | `N` | Skip the first N items; `--offset 20 --limit 10` pages. |
| `--distinct` | — | Dedup on the projected shape, keeping the first occurrence, e.g. `--select category --distinct`. |

### Aggregation (short-circuits projection / group-by)

#### `items list`

| Flag | Value | Meaning |
|---|---|---|
| `--count` | — | Count matching items: `{"count": 7}`. |
| `--count-distinct` | `FIELD` | Count distinct values of FIELD across matching items, null or missing excluded: `{"count_distinct": 14, "field": "task_ref"}`. |
| `--count-by` | `FIELD` | Bucket by FIELD, emit counts: `{"open": 7, "fixed": 12, "wontfix": 1}`. |
| `--group-by` | `FIELD` | Bucket by FIELD, emit item lists: `{"src/a.rs": [item, ...], "src/b.rs": [item, ...]}`. |

`--count`, `--count-distinct`, `--count-by`, `--group-by`, and `--pluck` are all members of the shape ArgGroup and are mutually exclusive.

### Output shapes (`--raw` / `--lines` / `--ndjson`)

#### `items list`

| Flag | Meaning |
|---|---|
| `--raw` | Emit a single bare scalar (no JSON framing). Requires a shape that collapses to one value: `--count`, `--count-distinct F`, or `--pluck F` when exactly one item matches. Errors on a multi-element pluck, `--count-by`, `--group-by`, or row output, and on row output combined with `--lines` / `--ndjson`; `--pluck F --raw --lines` emits one bare value per line. |
| `--lines` | Global. On a list, the `--ndjson` switch under the spelling the `--pluck` case reaches for: one JSON value per line instead of a JSON array. A no-op on the aggregate shapes, which are one value already. |
| `--ndjson` | One item per line instead of a JSON array. Composes with `--select` / `--exclude`, so a projected list is one compact object per line — the agent-facing table shape. Unprojected, each line is a full item. |

```bash
tomlctl items list ledger.toml --status open --count --raw         # → 7
tomlctl items list ledger.toml --where id=R22 --pluck symbol --raw # → old::fn
tomlctl items list ledger.toml --status open --pluck id --lines    # "R1"\n"R3"\n"R7"
tomlctl items list ledger.toml --status open --ndjson              # {...}\n{...}
tomlctl items list ledger.toml --status open --select id,severity,summary --ndjson
# {"id":"R1","severity":"major","summary":"…"}
# {"id":"R3","severity":"minor","summary":"…"}
```

**The `limited` header.** When `--limit` actually cuts rows, the list reports
`"limited": {"shown": n, "total": N}`, where the total is the count after filtering and
before the cut. Where it lands depends on the shape:

- Pretty row output is wrapped as `{"rows":[…],"limited":{…}}`.
- `--lines` row-object output gets a leading `{"limited":{…}}` line before the rows.
- `--ndjson`, `--pluck` and `--raw` stay header-free; they print
  `tomlctl: showing n of N rows` on stderr instead, as `--get` / `--template` do.

Nothing is added when the limit cut nothing, so an uncut list is still a bare array.

```bash
tomlctl tasks list --slug auth-overhaul --limit 1 --select id --lines
# {"limited":{"shown":1,"total":25}}
# {"id":1}
```

Anti-patterns, each seen in a real run — the output is already the shape you want, so never
post-process it:

- **Never merge stderr into a JSON parser's input.** `tomlctl … 2>&1 | python -c 'json.load(…)'` turns one tomlctl warning into a parser traceback that hides tomlctl's actual message. Leave stderr alone (and never `2>/dev/null` it either — see the note above).
- **Never re-render rows through a script.** `--select … --ndjson` already emits the projection; a hand-built pipe- or tab-delimited table breaks on the first summary containing that delimiter.
- **Never `| head -N` a list.** tomlctl has serialised everything by then; `--limit N` (with `--sort-by`) filters inside.
- **`items list` and `backlog list` return a bare array, not an envelope.** There is no `items` / `backlog` key to guess at; the one exception is the pretty `{"rows":[…],"limited":{…}}` wrapper a cutting `--limit` adds, above.
- **Never cut long text with `head -c` or a slice.** `--max-chars N` shortens every string to N characters plus a `…(+K)` marker, and `{field:N}` does the same inside a template.

### Single-item fetch

`items get <file> <ids>` takes ids comma- or space-separated. One id prints the object;
several print an array in the order given, duplicates collapsed. An unknown id fails the
whole call.

```bash
tomlctl items get .claude/backlog.toml B-1a2b3c4d --array backlog
tomlctl items get .claude/backlog.toml B-1a2b3c4d,B-2b3c4d5e B-3c4d5e6f --array backlog
```

#### `items get`

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--array` | array name | Array-of-tables to look the id up in, as for `items list`. | `items` |

## Sweep

`tomlctl sweep` walks the working tree rather than a ledger, so every site count comes from
one enumerator (`tomlctl capabilities` lists `sweep`).

### Sweep the tree for patterns

`tomlctl sweep -e <regex>…` runs one or more regexes over the repo's tracked files and emits
sorted `file:line` sites. A research agent writes a pattern finding's `instances` line from
this output instead of transcribing Grep results. Files come from
`git ls-files --full-name -z --cached --others --exclude-standard` at the git top-level
(`TOMLCTL_ROOT` overrides the root; outside a git tree the verb errors with `kind=other`),
so untracked-but-not-ignored files are swept and ignored files are not. Hits are keyed by
canonical path, so two listings of one file — this repo mirrors `claude/agents` and each
`claude/skills/<name>` under `.github/` through directory symlinks git holds as ordinary
blobs — report once, under the path the symlink resolves to (`claude/…`). A symlink that
resolves outside the root is never read; it counts under `skipped.unreadable`.

```bash
tomlctl sweep -e '(?-u:\bfn old_name\b)'
tomlctl sweep -e '(?-u:\bold_name\b)' -e 'OldName::' --exclude 'vendor/**' --max-hits 200
```

```json
{
  "hits": [{"file": "tomlctl/src/lib.rs", "line": 128, "pattern": 0}],
  "files_scanned": 662,
  "skipped": {"binary": 0, "oversize": 0, "unreadable": 0, "unenumerated": 1},
  "truncated": false,
  "coverage_complete": false
}
```

`hits` is sorted by file, then line; `pattern` is the index of the first `-e` that matched
the line, and a line matching several patterns or several times is one hit. `truncated` flips
to `true` at `--max-hits` distinct sites rather than erroring. `coverage_complete` is `true`
only when every `skipped` count is zero — a skipped file can hide a site, so a binary skip
counts. The `unenumerated: 1` above is a directory git could not open — on Windows a
junction whose target is gone, on Unix a directory without read permission (a dangling
symlink is a leaf there and never warns) — which makes `git ls-files` warn and continue at
exit 0; that warning is surfaced as one unenumerated entry and clears `coverage_complete`.

What the `git ls-files` basis does and does not cover:

- **Default exclusions**: `.claude/**` and `docs/flows/**` are dropped before scanning,
  because stores, the backlog and flow documents quote `sweep` strings and `instances`
  verbatim and every pattern would match its own record. `--exclude <GLOB>` adds to that
  list; it cannot remove from it.
- **Index entries, not disk files**: a staged-but-deleted file and a submodule gitlink both
  appear in the listing and fail to read; each counts under `skipped.unreadable` and never
  aborts the sweep. Submodule *contents* are never swept.
- **Very deep paths**: `core.longpaths` is unset on Windows, so a path over the platform
  limit can be dropped on git's side without a warning — a gap the tool cannot see.
- **Binary and oversize files**: a file is binary first by extension — a media, archive,
  font, executable or database extension (`png`, `pdf`, `zip`, `woff2`, `dll`, `sqlite` and
  the like, any case) skips without being opened, so a tree of tracked images costs no reads
  — and otherwise by a NUL byte in its first 8 KiB (ripgrep's heuristic, which also catches
  UTF-16 text). Anything over `--max-file-bytes` skips. All are counted, not fatal; an
  extension skip counts under `skipped.binary` like a sniffed one.

Patterns compile with `unicode-perl` and `unicode-case`, so `(?i)`, `\d`, `\w`, `\s` and
`\b` work as written. `\p{..}` classes are refused, and Unicode `\w` / `\W` repeats above
about 20 (`\w{21}`) exceed the compile-size limit; write `(?-u:\w)` there. Prefer
`(?-u:\b)` for word boundaries: it keeps the sweep on the fast DFA, where a Unicode `\b`
drops it to the slower PikeVM. The compile error names these rewrites. Matching is multi-line with CRLF awareness (`$` does not
match before a `\r`), and a pattern longer than 512 bytes is refused — the same cap
`items list --where-regex` applies.

#### `sweep`

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--pattern` / `-e` | regex, repeatable | Pattern to search for. Required at least once. | — |
| `--max-file-bytes` | bytes | Files larger than this are skipped and counted under `skipped.oversize`. | `4194304` |
| `--max-hits` | count | Stop after this many distinct `file:line` sites and set `truncated: true`. | `5000` |
| `--exclude` | glob, repeatable | Extra exclusion on top of `.claude/**` and `docs/flows/**`. | none |

The verb takes no ledger and no integrity flag; `--error-format text|json` and the
[output options](../SKILL.md#output-options) apply as everywhere, with `hits` as the rows —
`--lines` prints the header, then one hit per line, and `--template '{file}:{line}'` prints
bare sites.

