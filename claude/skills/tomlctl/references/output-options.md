# tomlctl — output options reference

The global flags that shape every command's output, the row and header split that decides what they act on, and that split per command. The [guidance canon](../SKILL.md#guidance-canon) cites this file for every shaping rule.

## Contents

- [Output options](#output-options)
- [Rows and header per command](#rows-and-header-per-command)

## Output options

Global flags shape the output of every command, so no tomlctl output needs `python`, `node`, `jq`, `head`, `tr` or a shell loop — most of which a stock Windows install lacks. Each is accepted before or after the subcommand (`tomlctl --get id items get <f> R1` and `tomlctl items get <f> R1 --get id` are the same call).

| Flag | Value | Effect |
|---|---|---|
| `--select <P1,P2>` | comma-separated paths | Keep only these fields — of each row on a row report, of the object otherwise. A dotted path keys the result by the path string: `{"policy.checkpoints":"milestones"}`. |
| `--omit <P1,P2>` | comma-separated paths | Drop these paths from every row and the header, or from the single object — the inverse of `--select`, for shedding one bulky field such as `body`. |
| `--limit <N>` | integer | Keep at most N rows. Row reports only; on a single object it is a `kind=validation` error. |
| `--where*` | `KEY=VAL`, repeatable | Filter the rows: the `--where` family of [query.md](query.md#filters-all-repeatable-all-and-combined) (`--where`, `-not`, `-in`, `-has`, `-missing`, `-gt`, `-gte`, `-lt`, `-lte`, `-contains`, `-prefix`, `-suffix`, `-regex`), on any row report. |
| `--rows <PATH>` | one path | Treat the array at PATH of a single-object report as the row set; the rest of the object becomes its header, and every row option then applies per element. |
| `--header` | — | Shape a row report's header — the report minus its rows — as a single object. |
| `--max-chars <N>` | integer | Cut every string value longer than N characters to its first N, followed by `…(+K)` where K is the number cut. On a command's text output the whole text is the one string cut, its trailing newline kept. |
| `--text-view` | — | Block view for reading prose: each object prints as `key: value` lines, a multi-line string as `key:` then its lines indented two spaces, scalar arrays comma-joined, nested objects as dotted keys. A row report prints its header block, then one block per row, separated by blank lines. |
| `--lines` | — | Compact NDJSON: a header line, then one row per line; one compact line for a single object. |
| `--get <PATH>` | one path | Bare values: one line per row on a row report; on a single object, the value itself, an array spread one element per line. Strings print unquoted. |
| `--template <T>` | template | One text line per row, or one for a single object. `{path}` is a placeholder, `{path:N}` the same cut to N characters as `--max-chars`, `{{` / `}}` literal braces, and `\n`, `\t` and `\\` in the literal text are a newline, a tab and a backslash; strings print bare, numbers and bools as literals, arrays and objects as compact JSON, null or missing as empty. |
| `-q` / `--quiet` | — | Print nothing on success; the exit code carries the result. Errors still go to stderr. |

A path is dot-separated, with a numeric segment indexing an array (`policy.checkpoints`, `files.0`). A `*` segment matches every element of an array or every value of an object: `--select 'deps.*.ref'` keys an array of every match by the path string, `--get` prints each match on its own line, and a template placeholder renders them comma-joined. Branches that do not resolve drop out, and an empty match set is not an error. Quote a wildcard path, as you quote every template.

`--get` and `--template` print a string value verbatim, so a value containing newlines spans several lines and a row is no longer one line; use `--lines` or `--select` when line-safety matters, and `--max-chars` when only the start of a long field is wanted. A value cut by `--max-chars` says how much is missing; re-run without it to read the full text.

```bash
tomlctl items get ledger.toml R22 --get symbol                 # old::fn
tomlctl items list ledger.toml --where status=open --get id    # R1\nR3
tomlctl tasks show 3 --slug auth-overhaul --select ref,status --lines  # {"ref":"…","status":"done"}
tomlctl tasks show 3 --slug auth-overhaul --with deps --select 'deps.*.ref'  # {"deps.*.ref":["…"]}
tomlctl tasks show 3 --slug auth-overhaul --with deps --rows deps --where status=done --get id
tomlctl tasks show 3 --slug auth-overhaul --with body --omit detail --max-chars 80 --lines
tomlctl tasks show 3 --slug auth-overhaul --with body --text-view
tomlctl tasks list --slug auth-overhaul --where-contains files=output.rs --template '{id} {title:30}'
tomlctl backlog check --summary '<summary>' --kind bug --area <area> --header --get verdict  # novel
tomlctl items orphans ledger.toml --template '{id}: {class}'   # R7: symbol-missing
tomlctl set .claude/flows/auth-overhaul/context.toml status review -q  # nothing; exit 0
```

**Rows versus header.** A report that holds a collection is a row report: either a bare array, or an object whose collection field carries the rows and whose other fields form its header. `--select`, `--omit`, `--get`, `--template`, `--where*` and `--limit` act on the rows; `--omit` and `--max-chars` reach the header too. A header field — `backlog check`'s `verdict`, `tasks check`'s `ok` — is read without `--header` when no row carries any of the requested paths, the header carries all of them, and no `--where*` or `--limit` is given: `tasks check --get ok` prints the header's `ok`. A path any row carries is always read from the rows, and under `--where*` or `--limit` a header path is refused with a hint naming `--header`, which shapes the header as a single object: `--header --get verdict`. Every other report is a single object, and the flags act on the object itself; `--rows <PATH>` turns one of its arrays into a row set (`tasks show <id> --with deps --rows deps`). `rows` names a report's row set whatever its field is called: on a single object with no `rows` field and exactly one array field, `--rows rows` re-roots on that field and a `--select`, `--get` or `--template` path whose first segment is `rows` reads it under that name (`plan emit commit-notes --get 'rows.*.id'` reads its `tasks`). `--rows <PATH>` on a row report whose row field is exactly PATH, or PATH `rows`, is a no-op; any other path is a `kind=validation` error naming that report's row field. `--header` on a single object returns the object. `--rows` excludes `--header`.

**Filters on any row report.** The `--where*` family is global. On `items list`, `backlog list` and `tasks list` the query engine applies it as before; every other row report, including one re-rooted by `--rows`, filters its rows before `--limit`. On a single object without `--rows` it is a `kind=validation` error that names `--rows`. A field holding an array matches element by element — `--where files=<path>` keeps a row whose `files` holds that path, `--where-not` keeps a row where no element equals it, and the comparison and string predicates match when any element does; `--where-has` / `--where-missing` still test for a non-empty value. A key absent from the row but containing `.` is read as a dotted path (`--where meta.owner=ann`). Give every `--where*` on one side of the subcommand: when values sit on both sides, clap keeps only those after it, so tomlctl refuses the split with `kind=validation` rather than filtering on half the predicates.

**Combinations.** `--get` excludes `--select`, `--omit` and `--template`; `--template` excludes `--omit`, and beside `--select` extends the selection with each template path it does not cover, cut before the path's first `*` segment, so the template reads every path it names (a template path that starts with `*` refuses `--select`); `--omit` excludes `--select`; `--rows` excludes `--header`; `--text-view` excludes `--get`, `--template`, `--lines` and `-q`, and composes with `--select`, `--omit`, `--max-chars`, `--where*`, `--limit`, `--rows` and `--header`; `-q` excludes every other output flag. Each refusal, and each path failure, is a `kind=validation` error under `--error-format json`. Options apply in this order: `-q` → `--rows` / `--header` → path validation → `--where*` → `--limit` → `--omit` / `--select` → `--max-chars` → `--get` / `--template` → `--lines` or the default style.

**Unknown paths.** When none of the `--select`, `--omit`, `--get` or template paths is present on any row of a non-empty row set, or on a single object, the call errors with the list of fields that do exist, plus `did you mean <path>?` for up to three matching paths one object level deeper — `backlog show <id> --get summary` suggests `item.summary`. A path no row carries passes beside one that matches and projects to absent (renders empty), so an optional field such as `promoted_to` can ride along in a `--select`; the cost is that a typo beside a valid path goes unflagged. A `--template` path is the exception: one that resolves on no row prints `tomlctl: --template path <path> matched nothing` on stderr, exit status unchanged, unless its first segment is an optional field a documented template names (`advisories`, `area`, `context`, `promoted_to`, `resolution`); `--error-format json` suppresses the line. A wildcard path is valid when the segments before its first `*` resolve on some row. The exception to both rules is a path that names a field of an array: it resolves nowhere, so when it matches on no row it is refused even beside a valid path — `flow doctor --select ok,checks.name` exits 1 with `did you mean checks.*.name?`. The suggestion is offered only when it resolves (or the array is empty); otherwise the error lists the fields the elements carry. Validation runs against the full row set before `--where*` and `--limit` cut it; a key missing from only some rows is omitted (or rendered empty) on those rows. An empty row set validates nothing and prints its empty result, so `tasks check --get class` on a clean store exits 0.

**Truncation.** When `--limit` actually removes rows, the report records `"limited": {"shown": n, "total": N}` — in the header of an object report; as a header line `{"limited":{…}}` before the rows of a bare-array report under `--lines`; and by wrapping a bare-array report as `{"rows":[…],"limited":{…}}` in pretty mode. Under `--get` / `--template`, which have no header, `tomlctl: showing n of N rows` goes to stderr instead (suppressed under `--error-format json`). `items list`, `backlog list` and `tasks list` report it the same way — pretty `{"rows":[…],"limited":{…}}`, a leading `{"limited":{…}}` line under `--lines` — except that their `--ndjson`, `--pluck` and `--raw` streams stay header-free and take the stderr line, so `--ndjson` output still feeds `items add-many` unchanged ([output shapes](query.md#output-shapes---raw----lines----ndjson)). No `limited` appears when nothing was cut. The list verbs refuse `--rows` and `--header`: their rows are the listed items.

**Write envelopes.** On a write's `{"ok":true,…}` envelope a shaping failure — an unknown path, `--limit` — prints the unshaped envelope, warns on stderr and exits 0: the write has landed, and an exit of 1 would invite a retry that applies it twice. `items add --id-prefix R … --get id` prints the minted id, and `flow record … --get id` the minted `E<n>`.

**Text output.** `get --raw`, `json get --raw`, `items next-id`, `tasks render --stdout`, `flow render-progress-log --stdout`, `tasks edges --dot`, `plan view --for human|worker` and `plan probes --emit` print text, not JSON: they honour `-q` and `--max-chars`, which cuts the whole text, and refuse every other output flag with one shared message (`` `--select` does not apply to this command's text output ``), followed by `; for JSON use` and the command's JSON form where it has one: `plan view --for digest`, or `tasks show <id> --with spec` for one task, on `plan view`, and `get`, `json get`, `items list` without `--raw` or `tasks edges` without `--dot`. `plan check` has no JSON form to name. `items sweep --update` prints a write envelope, so `--lines` there gives one compact line.

**`-q` and payload verdicts.** Most commands signal failure through a non-zero exit, so `-q` loses nothing. These carry their verdict in the payload and exit 0 regardless, so under `-q` they report only that they ran — read the payload instead: `flow stale`, `flow doctor`, `backlog check`, `items find-duplicates`, `plan drift`, `plan stage`, and `backlog evidence audit` without `--strict`.

## Rows and header per command

Under `--lines`, a report wrapped in an object emits its other fields as one header line first, then one row per line; the header is left out when the object has no other field. A bare-array report emits one element per line, so an empty one prints nothing. The header comes first so that a truncated read still sees the totals and the hazards. The same split decides what `--header` returns and what the row options act on.

| Verb | One row per | Header fields |
|---|---|---|
| `items clusters` | cluster | `batches`, `dropped_deps` |
| `items orphans` | orphan record | — |
| `items find-duplicates` | duplicate group | — |
| `items sweep` (read-only) | swept item | `skipped_items`, `files_scanned`, `coverage_complete`, `truncated` |
| `sweep` | `file:line` hit | `files_scanned`, `skipped`, `truncated`, `coverage_complete` |
| `inputs list` | input record | `path`, `revision` |
| `tasks edges` | edge | — |
| `tasks batches` | Kahn layer | — |
| `tasks check` | finding | `ok` |
| `plan check` | finding | `ok` |
| `tasks snapshot` | task row | every other snapshot field |
| `backlog check` | candidate | `verdict`, `dedup_id`, `thresholds` |
| `backlog check --ndjson` | probe (`line`, `summary`, `verdict`, `dedup_id`, `candidates`) | `thresholds` |
| `tasks train` | commit group (`ids`, `refs`, `files`, `checkpoints`, `shared_with_pending`) | `granularity` |
| `tasks update <id>,<id>` | updated row (`id`, `ref`, `changed`) | `ok` |
| `flow record --ndjson` | recorded entry | `ok`, `ids`, `path` |
| `backlog add-many` | input line's outcome (`line`, `action`, `id`) | `ok`, `path`, `created`, `added`, `bumped`, `skipped`, `advisories` |
| `backlog evidence audit` | finding | `root`, `counts` |
| `flow list` | flow | `ok`, `skipped` |
| `flow find-plans` | plan | — |
| `agents list` | agent record | — |
| `agents audit` | matching command (`agent`, `command`) | — |
| `blocks verify` | block | `ok` |
| `review list` | finding, projected `--for` a role | `for`, `count`, `references` |
| `review show` | finding or cell, projected `--for` a role | `for`, `references` |
| `review run list` | run | `ok` |
| `review run show` | signal | every other run field |

`items list`, `backlog list` and `tasks list` run on the query engine, whose `--lines` / `--ndjson` is documented under [output shapes](query.md#output-shapes---raw----lines----ndjson). `tomlctl capabilities` lists every output flag under its root `global_flags` key, and advertises them as features: `output_options` for the original six, then `path_wildcard`, `rows_header`, `global_where`, `array_predicates`, `max_chars`, `omit`, `template_width`, `list_limited`, `template_escapes`, `text_view` and `relaxed_refusals`.

`review digest`, `review stats`, `review catalogue` and `review export-v1` each print a single object, so `--rows` names the array to act on: `review digest --rows unverified` (or `contested`, `advisory`), `review stats --rows rows`, `review catalogue --rows entries`, `review export-v1 --rows exported`.
