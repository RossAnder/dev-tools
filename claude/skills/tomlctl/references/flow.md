# tomlctl — flow, integrity and maintenance reference

The cross-cutting half of the tomlctl surface: what `--verify-integrity` is accepted on and
what the `.sha256` sidecar does and does not promise, the machine-readable error envelope,
the envelope `flow list` returns, how the registry stores `binding.worktree`, what
`flow doctor --fix` repairs, and the infrastructure-only `blocks` verbs. The read verbs live in
[query.md](query.md) and the mutating ones in [write.md](write.md); the flow registry's own
verbs (`flow active|list|resolve|doctor|tracking`) are listed in
the Quick Reference table of [../SKILL.md](../SKILL.md).

## Contents

- [`--verify-integrity` support matrix](#--verify-integrity-support-matrix)
- [Sidecar files](#sidecar-files)
  - [Line endings](#line-endings)
- [Error format (`--error-format json`)](#error-format---error-format-json)
- [Flow verbs](#flow-verbs)
  - [`flow active add`](#flow-active-add)
  - [`flow doctor --fix`](#flow-doctor---fix)
  - [`flow list`](#flow-list)
  - [`flow tracking`](#flow-tracking)
- [Advanced / maintenance](#advanced--maintenance)
  - [`blocks verify`](#blocks-verify)

## `--verify-integrity` support matrix

`--verify-integrity` is a **per-subcommand flag**, not a global. A read verb that takes it verifies the target before reading. Every write verb carries it in the write bundle: when the target exists, the verb verifies it inside the write lock, before the read that precedes its write, and a mismatch or a missing sidecar is `kind=integrity` with nothing written. A target not created yet has nothing to verify. The table lists the read verbs and the `plan` writers, whose notes name the stores they check, since a `plan` verb takes a slug rather than a file. Any verb neither listed nor in the write bundle rejects the flag at the clap layer. See [Sidecar files](#sidecar-files) for what it checks.

| Subcommand | `--verify-integrity` |
|---|---|
| `tomlctl get` | yes |
| `tomlctl parse` | yes |
| `tomlctl validate` | yes |
| `tomlctl items list` | yes |
| `tomlctl items get` | yes |
| `tomlctl sweep` | n/a |
| `tomlctl tasks show` | yes |
| `tomlctl tasks list` | yes |
| `tomlctl tasks edges` | yes |
| `tomlctl tasks ready` | yes |
| `tomlctl tasks closure` | yes |
| `tomlctl tasks check` | yes |
| `tomlctl tasks snapshot` | yes — checks `tasks.toml` and each of `agents.toml` and `plan.toml` that is present |
| `tomlctl plan check` | yes — checks `plan.toml` and `tasks.toml` |
| `tomlctl plan view` | yes — checks `plan.toml` and `tasks.toml` when present |
| `tomlctl plan stage` | yes — checks `plan.toml` and `tasks.toml` |
| `tomlctl plan gate` | yes — checks `plan.toml` and `tasks.toml` |
| `tomlctl plan drift` | yes — checks `plan.toml` and `tasks.toml` |
| `tomlctl plan open` | yes — checks an existing `plan.toml`, and `backlog.toml` under `--from` |
| `tomlctl plan decide` | yes — checks `plan.toml` |
| `tomlctl plan contract` | yes — checks `plan.toml` |
| `tomlctl plan handover set` | yes — checks `plan.toml` |
| `tomlctl plan handover done` | yes — checks `plan.toml` |
| `tomlctl plan run start` | yes — checks `plan.toml` |
| `tomlctl plan run finish` | yes — checks `plan.toml` |
| `tomlctl plan run abandon` | yes — checks `plan.toml` |
| `tomlctl plan run skip` | yes — checks `plan.toml` |
| `tomlctl plan milestone add` | yes — checks `tasks.toml` |
| `tomlctl plan milestone update` | yes — checks `tasks.toml` |
| `tomlctl plan probes` | yes — checks `tasks.toml`, under `--emit` and `--record` alike |
| `tomlctl plan approve` | yes — checks `plan.toml` and `tasks.toml` first, then each store it writes |
| `tomlctl agents list` | yes |
| `tomlctl backlog check` | yes |
| `tomlctl backlog list` | yes |
| `tomlctl backlog show` | yes |
| `tomlctl backlog get` | yes |
| `tomlctl backlog next` | yes |
| `tomlctl backlog cluster` | yes |
| `tomlctl backlog evidence dir` | yes |
| `tomlctl backlog evidence audit` | yes |
| `tomlctl inputs list` | yes |
| `tomlctl owners list` | yes |
| `tomlctl review list` | yes |
| `tomlctl review show` | yes |
| `tomlctl review digest` | yes |
| `tomlctl review report` | yes |
| `tomlctl review stats` | yes |
| `tomlctl review catalogue` | yes |
| `tomlctl review schema` | yes |
| `tomlctl flow doctor` | accepted without `--fix`, where its sidecar checks run regardless; refused with `--fix`, which repairs what the flag refuses |
| `tomlctl flow list` | yes |

`tomlctl blocks verify` intentionally does NOT accept `--verify-integrity` (it operates on markdown with no sidecar pair), and neither does the standalone `tomlctl sweep` — it searches tracked files and reads no TOML at all.

## Sidecar files

Every write produces (and every read can verify) two sidecars, one beside the target TOML and one under `.claude/.locks/`:

- **`<file>.sha256`** — integrity sidecar in standard `sha256sum` format (`<64-lower-hex>  <basename>\n`, two spaces between digest and basename, trailing newline). Written by default on every write (atomic tempfile+rename, under the same lock as the primary write). Verified by `--verify-integrity` on reads (see the [support matrix](#--verify-integrity-support-matrix)). Any write to the store rewrites it.
- **`.claude/.locks/<hash>.lock`** — exclusive advisory lock acquired by every write path; prevents concurrent mutators from corrupting the file. On Windows this is a mandatory lock; see the lock-recovery note under [Constraints and gotchas](../SKILL.md#constraints-and-gotchas).

```bash
# Default — writes both context.toml and context.toml.sha256
tomlctl set context.toml status review

# Skip the sidecar (e.g. read-only-ish FS, or hand-editing before the next write).
tomlctl set-json context.toml scope --json '["src/**"]' --no-write-integrity

# Fail on a sidecar refresh failure after the JSON write, rather than warn.
tomlctl json set .claude/config.json key --json '"value"' --strict-integrity

# Verify on read — errors if sidecar is missing OR the digest disagrees.
tomlctl items list ledger.toml --where status=open --verify-integrity
```

- **Missing sidecar under `--verify-integrity`** → hard error naming the expected path; never auto-regenerated. The next write to the store materialises it, and `flow doctor --fix` regenerates it unless the file holds CRLF, which it refuses: see [Line endings](#line-endings).
- **Digest mismatch** → hard error naming both expected (from sidecar) and actual (from current bytes). The cause is an out-of-band edit, a corrupted sidecar, or line endings; when the CRLF-folded bytes match the sidecar, the error adds a clause saying only the line endings differ, and [Line endings](#line-endings) applies. Resolve by a human; `tomlctl` never auto-repairs.
- **Sidecar write failure on a TOML write** (`set`, `set-json`, and the `tasks`, `backlog` and `flow` writers) → always a hard error. The sidecar is persisted first, so its failure leaves the TOML untouched; a TOML persist that fails after it puts the previous sidecar back, or removes it if there was none, and errors too. `--strict-integrity` has no effect here.
- **Sidecar refresh failure after a successful primary write** — `json set` and `json unset`, which write the primary first → stderr warning and exit 0 by default (the data is durable; the next write rebuilds the sidecar). `--strict-integrity` flips this to a hard error.
- **`--allow-outside`** applies identically — the sidecar lands next to the target wherever that is.
- **`flow doctor`** checks the sidecars of `context.toml` and `tasks.toml`, plus `plan.toml`'s through a `plan-sidecar` check that appears only when that file exists.

> `.sha256` is not a MAC — it detects accidental corruption and out-of-band edits, not an adversary with write access. Hostile-actor threat models still require auditing the ledger's git history.

### Line endings

Digests cover a file's raw bytes. A checkout that rewrites a store to CRLF therefore fails its sidecar over a change nobody made, and a digest stamped over those CRLF bytes would fail on every LF checkout of the same commit. So `flow doctor --fix` refuses a `.toml` holding CRLF, naming the fix below.

If the store shows CRLF (`git ls-files --eol <store>` reports `w/crlf`), recover in this order, and do not run `flow doctor --fix` first:

1. Pin `.claude/**/*.toml` and `.claude/**/*.sha256` to `text eol=lf` in that repo's `.gitattributes`.
2. Remove the store and its `.sha256` sidecar. Git treats a CRLF working copy of a file whose index form is LF as unchanged, so a checkout alone leaves it CRLF.
3. `git checkout -- <store> <store>.sha256`. This restores the index form, so a write to the store not yet staged is lost.

## Error format (`--error-format json`)

`--error-format json` is a global flag on the top-level command. When set, errors are written to **stderr** as a compact single-line JSON envelope:

```
{"error":{"kind":"<kind>","message":"<prose>","file":null|"<path>","arg":null|"<arg>"}}
```

`arg` names the CLI argument the error is about by its clap id (e.g. `to`, `ids`) where a verb tags one — `backlog triage` does — and is `null` otherwise. A batch verb's refusal of its `--ndjson` source or one of its rows carries `ndjson`, a row's message opening `line N: ` with the row's 1-based source line, blank lines counted; a source naming no rows reads `the --ndjson batch names no rows`. A refusal met only when the rows are applied to the store, such as an id no row holds, a dangling edge or an undeclared milestone, may name the record instead of the line and leave `arg` `null`; `backlog triage` gives `ids` for an unknown item. A line that is not a JSON object is refused before any row is read, with `arg` `ndjson` except from `review add`, `review cover --ruled-out`, `review escalation record`, `review escalation fix`, `review reproduce`, `review triage --convert` and `plan run duplicates`, which leave it `null`. Exit code stays 1 on error. Success paths are unchanged — text output on success is byte-identical to default mode.

```bash ignore-guidance-lint
tomlctl --error-format json get /nonexistent/ledger.toml 2>&1 >/dev/null
# {"error":{"kind":"not_found","message":"...","file":"/nonexistent/ledger.toml","arg":null}}
```

Closed taxonomy (the table lists representative sites per kind, not every call site; untagged `bail!` sites fall through to `other`):

| `kind` | Emitted from |
|---|---|
| `not_found` | `io.rs` — target file missing at the path the caller passed; `get` and `json get` — a dotted path that holds nothing, with `file` set; `backlog triage` — no item with the given id |
| `integrity` | `integrity.rs` — sidecar hash mismatch or missing under `--verify-integrity` |
| `parse` | `io.rs` — malformed TOML at the document root |
| `validation` | `query.rs` / `items.rs` — flag-mutex violations; `backlog check --ndjson` — a per-line validation error; `backlog check --summary '@<file>'` — a summary payload the validation refuses |
| `other` | any untagged error — the downcast returned `None` |

Prefer `--error-format json` + `.error.kind` switching over regex-matching stderr text when branching on error class. `not_found` alone does not say a file is missing: `get` and `json get` give it, with `file` set, for a dotted path that holds nothing, and the `tasks`, `backlog` and `review` verbs for an unknown id. To create a ledger only when it is absent, test for the file.

## Flow verbs

`flow active add` and `flow doctor` carry the shared write bundle — `--allow-outside`, `--no-create`,
`--no-write-integrity`, `--strict-integrity`, `--verify-integrity` — and `flow list`
the read bundle, `--verify-integrity` and `--strict-read`. A table
below lists a bundle flag only where the verb gives it its own meaning. Every verb also takes the global `--error-format`.

### `flow active add`

Adds a row to `.claude/active-flow.toml`, the tracked registry of active flows, or replaces the row that slug already has. The `[active.binding]` fields are advisory hints for `flow resolve`, not part of the row's identity:

```toml
schema_version = 1
[[active]]
slug = "feature-x"
last_used = "2026-05-08T14:32:00Z"
[active.binding]
branch = "feat/x"
worktree = "."
scope = ["src/foo/**"]
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--slug` | slug | The row's key. | required |
| `--branch` | name | `binding.branch`. | omitted |
| `--worktree` | path | `binding.worktree`, stored as described below. | omitted |
| `--scope` | glob | `binding.scope`. Repeatable. | `[]` |
| `--dry-run` | — | Write nothing; emit `{"ok":true,"dry_run":true,"would_change":{…}}`. | off |

Every clone and linked worktree holds a copy of this file, so `binding.worktree` is stored relative to the main worktree's root, with `/` separators: `.` for the primary checkout, `sub` for a path under it, `../x` for a sibling linked worktree. The main worktree is the parent of the git common dir. The repo root stands in for it when git cannot answer, when that root is not a git top level (`TOMLCTL_ROOT` inside a repo), and in a submodule or bare repo.

- **Writes.** `flow active add` turns an absolute `--worktree` into that spelling. An absolute path with no relative spelling, on another drive or in another platform's form, is stored as given. A relative `--worktree` is read as already relative to the main worktree, not to the working directory, so `--worktree .` in a linked worktree names the primary checkout.
- **Normalising.** `flow active touch` (for its own row) and [`flow doctor --fix`](#flow-doctor---fix) rewrite an absolute value at or under the main worktree to its relative spelling, and leave every other value as it is.

### `flow doctor --fix`

Applies the repairs below and lists each in the envelope's `fixes_applied`, by `name`, with its `scope`, `action` and `ok`. With `--dry-run` it writes nothing and reports what it would do. It never creates a missing artifact, and `--verify-integrity` is refused with `kind=validation`. A row still holding a machine-local worktree after the pass, or on a run without `--fix`, raises one aggregated line on `warnings`.

| Fix `name` | Repairs | Leaves alone |
|---|---|---|
| `sidecar-refresh` | A missing or mismatched `.sha256` sidecar, regenerated from the file's current bytes. | A `.toml` holding CRLF, refused with `ok: false`; see [Line endings](#line-endings). |
| `active-prune` | A registry row whose flow directory no longer exists, removed. | Rows whose flow exists. |
| `active-worktree-relative` | A surviving row's absolute `binding.worktree` at or under the main worktree, rewritten to its relative spelling. | Relative values, absolute values outside the main worktree (a sibling path or another machine's), and values in another platform's form. |

### `flow list`

Reads every `.claude/flows/<slug>/context.toml` and returns the readable ones under `flows` and the unreadable ones under `skipped`:

```bash
tomlctl flow list --status draft
# → {"ok":true,
#    "flows":[{"slug":"<slug>","status":"draft","updated":"<date>","plan_path":"docs/flows/<slug>/brief.md","branch":"<branch>","scope":[]}],
#    "skipped":[{"path":".claude/flows/<other>/context.toml","reason":"TOML parse error at line 2: key with no value, expected `=`"}]}
```

- **`flows`** — one row per readable flow that passes the filters. `status`, `updated` and `plan_path` are `""` when absent; `branch` is omitted when absent; `scope` defaults to `[]`.
- **`skipped`** — one entry per `context.toml` that could not be read or parsed, with its repo-relative `path` and a one-line `reason`. `--status`, `--branch` and `--active-only` never hide an entry here, since an unreadable file has no fields to filter on. `ok` stays `true` when rows are skipped.

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--status` | status | Keep flows whose `context.toml` `status` matches exactly. | all |
| `--branch` | name | Keep flows whose `context.toml` `branch` matches exactly. | all |
| `--active-only` | — | Keep only slugs present in `.claude/active-flow.toml`. | off |
| `--verify-integrity` | — | Also skip a `context.toml` whose `.sha256` sidecar is missing or does not match, with the verifier's message as the `reason`. | off |
| `--strict-read` | — | Turn the first skipped `context.toml` into an error instead — `kind=integrity` for a sidecar failure, `kind=parse` otherwise. | off |

### `flow tracking`

Prints or sets whether this clone keeps its flow and tomlctl stores in git. The mode is `unset`, `tracked` or `local`, read from the clone's git config key `tomlctl.flowStores`. With no such key, the legacy project key `tomlctl.flowStoresTracked = true` in `.claude/settings.json` reads as `tracked`; anything else reads as `unset`.

```bash
tomlctl flow tracking
# → {"mode":"local","source":"git-config"}
tomlctl flow tracking --set local
# → {"ok":true,"mode":"local","source":"git-config","exclude":".git/info/exclude","block":"written","still_tracked":[".claude/backlog.toml"]}
tomlctl flow tracking --set local --untrack
# → {...,"untracked":[".claude/backlog.toml"],"still_tracked":[]}
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--set` | `tracked` or `local` | Write `tomlctl.flowStores` to the clone's git config. `local` also writes the exclude block and lists in `still_tracked` every store path the index still tracks; `tracked` removes the block. | off: print `{mode, source}` |
| `--untrack` | — | Only with `--set local`, refused otherwise: `git rm --cached -r --quiet` the still-tracked paths, keeping the working copies, and list them in `untracked`. Commits nothing; committing is the caller's step, after the user confirms it. | off |

`source` is `git-config`, `settings-legacy` or `unset`. The exclude block lives in the common git dir's `info/exclude`, so a linked worktree shares it, between the marker lines `# >>> tomlctl flow stores (local)` and `# <<< tomlctl flow stores (local)`. It covers `.claude/flows/`, `docs/flows/`, the backlog, inputs, owners and active-flow stores with their sidecars, `.claude/layout.toml`, `.claude/backlog-evidence/`, `.claude/review/`, `.claude/.locks/`, `.implement-runs/` and `.review-runs/`. Writing it replaces any block already there, so `block` reads `unchanged` on a repeat; it is `written`, `removed` or `absent` otherwise. The verb changes no tracked file: it writes only the git config, the exclude file and, with `--untrack`, the index.

In a clone whose mode is `local`, any tomlctl write that creates a store the block covers first rewrites a missing or out-of-date block, so a store kind added after the mode was set is ignored from its first write. A write to an existing store does not check the block, a `tracked` or `unset` clone is left alone, and a refresh that fails never fails the store write: it prints a warning when stderr is a terminal.

tomlctl's lock directory `.claude/.locks/` and runs root `.implement-runs/` each get a `.gitignore` holding `*` whenever tomlctl makes or uses them without one, in either mode; an existing `.gitignore` there is never rewritten.

## Advanced / maintenance

Infrastructure-only primitives — no flow command invokes these directly.
`scripts/verify-shared-blocks.sh` is **canonical**: it is what the pre-commit hook runs, and
these are a Rust mirror held no laxer than it, so a tree the shell verifier rejects must never
verify here. Reach for them for an ad-hoc parity check without the bash+gawk dependency. The
in-crate `blocks_verify_reproduces_shell_hashes` and `blocks_verify_agrees_with_shell_gate`
tests pin the mirror to the shell verifier's hashes and to its verdicts.

### `blocks verify`

Checks that named shared blocks are byte-identical across a set of files, mirroring `scripts/verify-shared-blocks.sh` without the bash+awk dependency. Blocks are delimited by `<!-- SHARED-BLOCK:<name> START -->` … `<!-- SHARED-BLOCK:<name> END -->` markers (markers excluded from the hash; content between them joined by `\n`).

```bash
tomlctl blocks verify claude/agents/implement-deep.md claude/agents/implement-lite.md --block forbidden-working-tree-ops --block backlog-candidates
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| *(positional)* | files | Markdown files whose spans are compared. | — |
| `--block` | name | Block to verify. Repeatable. Name only blocks the listed files actually carry — a `--block` naming an absent marker exits non-zero; `scripts/shared-blocks.toml` enumerates which files carry which markers. | every block present in the first listed file |

Output is JSON (`{"ok":true|false,"blocks":[...]}`); exit code 0 on success, non-zero on drift, on a missing marker, and on a span that extracts empty between its markers — two carriers whose spans are both empty hash the same digest of nothing, so parity there reports having compared nothing.

A block that lost a file to any of those three carries an optional `defects` array beside its `missing` list, one entry per file with no usable span:

```json
{"name":"backlog-candidates","defects":[{"file":"claude/agents/implement-lite.md","reason":"extracted-empty"}],
 "ok":false,"hash":"<64-lower-hex>","files":["claude/agents/implement-deep.md"],
 "missing":["claude/agents/implement-lite.md"]}
```

`reason` is `missing-marker`, `marker-trailing-cr` (a marker still has a
trailing `\r` after CRLF normalisation) or `extracted-empty`. Each block result
has an `ok` boolean: it is true only when every listed carrier has a non-empty
span and all surviving hashes agree. The key is omitted from neither success nor
failure results, so callers can inspect one block without inferring its status
from the top-level `ok`. Does NOT accept `--verify-integrity` / `--allow-outside` / `--no-write-integrity` / `--strict-integrity` (markdown has no sidecar pair; `blocks verify` never writes).
