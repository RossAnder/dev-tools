# tomlctl — write reference

The generic mutating half of the tomlctl surface: `set` and `set-json`, together with the
cross-cutting behaviours they carry — auto-create on first write, `--dry-run` preview, stamping,
payload input and the owned-store refusal. The read-only verbs live in [query.md](query.md); the
stores with their own verb groups (`tasks`, `backlog`, `inputs`, `owners`, `plan`, `review`) are written by
those verbs, documented in their own references.

## Contents

- [Common recipes](#common-recipes)
- [Write operations](#write-operations)
  - [Auto-create on first write](#auto-create-on-first-write)
  - [`last_updated` stamping](#last_updated-stamping)
  - [`set`](#set)
  - [`set-json`](#set-json)
  - [Stdin input for large JSON payloads](#stdin-input-for-large-json-payloads)
  - [TOML record files](#toml-record-files)
  - [Owned stores](#owned-stores)
- [Dry-run](#dry-run)

## Common recipes

```bash
# 1. Update a flow context in one write; its root `updated` refreshes with it
tomlctl set .claude/flows/<slug>/context.toml --set status=in-progress --set tasks.completed=4
```

```bash
# 2. Set an array in one write
tomlctl set-json .claude/flows/<slug>/context.toml scope --json '["src/auth/**","src/routes/**"]'
```

```bash
# 3. Count open items as a bare integer
tomlctl items list ledger.toml --where status=open --count --raw
```

## Write operations

Writes preserve every field the tool didn't touch, including `created`. Key order within tables is preserved. The write bundle every verb below carries — `--allow-outside`, `--no-create`, `--no-write-integrity`, `--strict-integrity`, `--verify-integrity`, `--no-stamp`, `--dry-run` — is covered once, in [Auto-create on first write](#auto-create-on-first-write), [`last_updated` stamping](#last_updated-stamping), [Dry-run](#dry-run) and, for the integrity flags, [flow.md](flow.md); the tables list only each verb's own flags.

### Auto-create on first write

`set` and `set-json` **create a missing target file by default** instead of erroring. On a missing file the tool seeds a starting document, then applies and persists the verb's mutation transactionally:

- **The recognised flow files** (matched on basename: `backlog.toml`, `tasks.toml`, `plan.toml`, `agents.toml`) seed a skeleton `schema_version = <n>` (TOML integer, the version below) + `last_updated = <today>` (bare date).
- **Any other path** seeds an empty document (`{}`).

The seed is only the *starting* doc — the verb's mutation must still succeed against it.

**Envelope.** Write-success envelopes carry `"created": <bool>` and `"path": "<file>"` alongside any verb-specific keys.

**Stderr guidance.** When a file is created, exactly one line is written to stderr:

- recognised flow file → `tomlctl: created new file <path> (schema_version=<n>)`, where `<n>` is the version it was seeded at (the store's own current version for `tasks.toml` and `backlog.toml`, 1 for `plan.toml` and `agents.toml`)
- any other path → `tomlctl: created new file <path>`

**`--no-create`.** Pass `--no-create` (a write-side flag) to restore the strict behaviour: a missing file yields `kind=not_found` and nothing is created. Use it in typo-cautious scripts that must distinguish "mutate an existing file" from "accidentally spawn a new one".

```bash
# Strict: error with kind=not_found instead of seeding a new file.
tomlctl set .claude/flows/<slug>/context.toml status review --no-create
```

> **`--allow-outside` interaction (double opt-out).** `--allow-outside` turns the `.claude/` containment guard into a no-op, and auto-create is on by default — so `--allow-outside` + a path typo can silently create a stray file ANYWHERE on disk, not just inside `.claude/`. This is a deliberate explicit double opt-out; `--no-create` is the escape hatch. Treat `--allow-outside` write paths as auto-create-capable and pair them with `--no-create` whenever the target is expected to already exist.

Not every write pipeline auto-creates: `tomlctl flow active` (the active-flow registry) already bootstraps on missing and gains no `created` field. `tomlctl json set` creates a missing file, starting from `{}`, with no `created` field in its envelope; `json unset` on a missing file succeeds and creates nothing. Under `--no-create` `flow active add`, `remove` and `touch`, `json set` and `json unset`, and their dry runs, refuse a missing file with `kind=not_found`.

### `last_updated` stamping

`set` and `set-json` refresh the root `last_updated` to today's date (UTC) as part of the same write — there is no second `set … last_updated` call to make. The rule:

- **Existing key only.** A file whose root has no `last_updated` never gains one; recognised flow files are [seeded](#auto-create-on-first-write) with it.
- **Changed writes only.** A write that changes nothing leaves the file and its date alone. A `--dry-run` preview is never stamped.
- **The caller's own value wins.** `set <file> last_updated 2026-04-18` (or `set-json` on that key) keeps that date.
- **`--no-stamp`** leaves `last_updated` as it is. Use it for an interim checkpoint write that must not mark the file fresh before the run completes.

**`updated` on a flow context.** On a file named `context.toml`, `set` and `set-json` also refresh an existing root `updated` to today, under the same three rules: only when the root already has the key, only when the write changed something else, and never over an `updated` the write sets itself. `--no-stamp` suppresses both stamps. No other file's `updated` is touched.

The `tasks`, `backlog`, `inputs`, `owners` and `agents` writes stamp their own stores and take no `--no-stamp`. The library functions glimpse links never stamp.

### `set`

Sets scalars at dotted key paths, in one write: the positional `PATH VALUE` pair and every `--set PATH=VALUE`. Both forms infer the type the same way; the positionals are optional when a `--set` is given. Update a flow's `context.toml` with one `set`, not one call per key:

```bash
tomlctl set .claude/flows/auth-overhaul/context.toml status review --set tasks.completed=4 --set tasks.in_progress=1
tomlctl set path/to/file.toml when 2026-04-17T10:00:00Z --type datetime
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--type` | `str` \| `int` \| `float` \| `bool` \| `date` \| `datetime` | Force the positional pair's TOML type when inference would go wrong (`42` meant as a string, a timestamp meant as a datetime). It never applies to a `--set` pair. | inferred: `YYYY-MM-DD` → date, `true`/`false` → bool, digits → int, else string |
| `--set` | `PATH=VALUE`, repeatable | Another scalar in the same write, split on the first `=`. A path given twice, here or as the positional, is an error and nothing is written. | none |

**Git Bash rewrites a leading `/`.** MSYS path conversion turns a `--set` value that starts with `/` into a Windows path. Prefix the call with `MSYS_NO_PATHCONV=1`.

### `set-json`

Sets a non-scalar at a path — an array such as `scope`, or a whole subtable such as `[artifacts]`. ISO-date strings (`YYYY-MM-DD`) are auto-promoted to TOML date literals.

```bash
tomlctl set-json .claude/flows/auth/context.toml scope --json '["src/auth/**","src/routes/**","src/middleware/auth.rs"]'
tomlctl set-json .claude/flows/auth/context.toml artifacts --json '{"tasks":"tasks.toml"}'
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--json` | JSON value, `-` or `@<path>` | The replacement value at the path. | required |

Date-shaped strings (`YYYY-MM-DD`) in the `DATE_KEYS` set — `created`, `updated`, `last_updated`, `resolved`, `date`, `promoted`, `dismissed`, `last_seen`, `parked`, `taken` — are automatically promoted to TOML date literals. The `DATE_KEYS` constant in `tomlctl/src/convert.rs` owns the set; check it there when a field you expected to promote stayed a quoted string.

### Stdin input for large JSON payloads

All JSON-accepting flags (`--json` on `set-json`, `backlog` and `tasks` verbs, `--ndjson` where a verb takes it) take three spellings: a literal, `-` for stdin, or `@<path>` to read a file; a `.toml` path is a record file (`[[record]]` rows, converted to the JSON the flag expects). Stdin is capped at 32 MiB and a payload past the cap is an error, never a silent partial batch; tomlctl refuses to block on an interactive TTY; and only one flag per invocation may be `-`, because a process has one stdin (a second errors with `stdin already consumed by another flag on this invocation`). Quote an `@<path>` value (`'@payload.json'`): PowerShell drops an unquoted `@name` as splatting syntax.

Pick the input by what you are writing, the same way on every platform:

- **A verb without field flags** (`backlog add` / `check`, `json set`, `inputs`, `tasks add-many`) — inline single-line JSON for a short machine-built value; otherwise stage the payload with the Write tool and pass `--json '@<path>'` or `--ndjson <path>`. A verb that reads a text value from `-` takes a staged file by redirection (`backlog check --summary - < .claude/flows/<slug>/_summary.txt`).
- **Many entries or a whole payload** — stage it with the Write tool and pass `--ndjson <path>` or `--json '@<path>'`. A staged file has no size limit and no quoting to get wrong.
- **A few short machine-built rows** — the single-line pipe, `printf '%s\n' '<row>' '<row>' | tomlctl … --ndjson -` (or a PowerShell string array). It is one command line, not a heredoc.

**No multi-line heredocs.** On Windows they fail intermittently: the Bash-tool transport to Git Bash can append CR bytes to the terminator, so the body either aborts the whole command (`bash: -c: line N: unexpected EOF while looking for matching \`''`) or lands partly — tomlctl writes the first rows, then bash runs the rest of the body as shell commands (`/c/Users/ros…: Permission denied`), which surfaces as a "false interrupt". A PowerShell here-string or long string-array pipe fails the same way. A staged file avoids every one of these, so it is the form on Linux and macOS too.

When `-` meets an interactive terminal instead of a pipe, tomlctl refuses rather than waiting; the error names the ways out — stage the text in a file and redirect it in, or pass the value literally.

### TOML record files

A path ending `.toml` (any case) given to `--ndjson <path>`, `--json '@<path>'` or any other `@path` JSON flag is read as TOML and converted to the JSON the flag expects. Literals, `-` stdin and every other extension are unchanged. TOML suits prose: a `'''` block needs no escaping, so quotes, backticks, `$` and backslashes arrive as typed.

```toml
[[record]]
summary = "Retry loop swallows the final error"
kind = "defect"
area = "src/retry.rs"
problem = '''
The loop in `retry()` drops the last `Err` and returns `Ok(())`,
so a caller sees "$HOME/cache" as written, backslashes (C:\tmp) included.
'''

[[record]]
summary = "Second capture"
kind = "debt"
area = "src/lib.rs"
```

```bash
tomlctl backlog add-many --ndjson .claude/_batch.toml
```

- **Shape.** Any top-level `record` array is the rows, whether written `[[record]]` or `record = [{…}]` (the two cannot be told apart). A non-table element is refused naming `record N (line L)`. `record` beside any other top-level key is refused. Without a `record` array the whole table is one object.
- **`line N` is record N.** An NDJSON consumer receives one line per row, so `line N` in a downstream error names the Nth record.
- **Multi-line strings** (`'''` or `"""`, at any depth) get CRLF read as LF and exactly one trailing newline trimmed, as `--set-file` does, so a block whose closing delimiter sits on its own line reads back as typed. Single-line strings are kept as written. One leading byte-order mark is stripped. TOML dates become strings.
- **Prose containing `'''`** falls back to `"""…"""`, where each `\` is written `\\`.
- **Syntax errors** forward toml's line, column and caret, prefixed with the path.
- **No `null`.** TOML cannot express it, so a payload needing an absent-field marker takes the JSON form.
- **No size cap** applies to a file payload.

### Owned stores

Each store below has a verb group that validates its writes, so the generic writers refuse it:

| Store | Owning verbs |
|---|---|
| `.claude/backlog.toml` | `backlog` |
| `.claude/inputs.toml` | `inputs` |
| `.claude/owners.toml` | `owners` |
| `.claude/flows/<slug>/tasks.toml` | `tasks` |
| `.claude/flows/<slug>/plan.toml` | `plan` |
| `.claude/flows/<slug>/review.toml`, `.claude/review/<scope>.toml` | `review` |

`set` and `set-json` aimed at one fail with `kind=validation` before any lock or dry-run. The message names the owning verb and the replacement, then `pass --raw-store to write it generically`.

- **Classification** uses the trailing path components after resolving `..`, junctions, symlinks and Windows case, so a detour reaches the same verdict.
- **Unguarded.** Reads are not refused.
- **`--raw-store`** bypasses the refusal, for a repair the owning verbs cannot make:

```bash
tomlctl set .claude/flows/<slug>/tasks.toml last_updated 2026-04-18 --raw-store
```

- Library callers (glimpse) are unaffected.

## Dry-run

`set`, `set-json`, `json set`, `json unset` and `flow active add`, `remove` and `touch` take `--dry-run`; another write verb takes it only where its own flag table lists it. It reports the computed mutation and touches no file or sidecar. The dry-run path runs the same compute stage as the real path — mutation logic cannot drift between preview and apply. A target outside `.claude/` still needs `--allow-outside`.

The envelope reports `kind: "scalar"` with the old and new value at the path; a `set` with more than one pair reports a `pairs` array of those objects in place of `would_change`.

```bash
tomlctl set foo.toml status review --dry-run
# {"ok":true,"dry_run":true,"would_change":{"kind":"scalar","path":"status","old":"draft","new":"review"}}

tomlctl set .claude/flows/<slug>/context.toml status in-progress --set tasks.total=17 --dry-run
# {"ok":true,"dry_run":true,"pairs":[{"kind":"scalar","path":"status","old":"draft","new":"in-progress"},{"kind":"scalar","path":"tasks.total","old":0,"new":17}]}
```
