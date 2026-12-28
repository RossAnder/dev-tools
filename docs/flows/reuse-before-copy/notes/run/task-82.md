Status: done — TOML and JSON stores share the lock key, the pre-write integrity check and the refusal of an absent path

```toml run-note
files_touched = [
  "claude/skills/tomlctl/references/flow.md",
  "tomlctl/src/cli/dispatch.rs",
  "tomlctl/src/convert.rs",
  "tomlctl/src/io.rs",
  "tomlctl/src/json.rs",
  "tomlctl/tests/integration.rs",
  "tomlctl/tests/json.rs",
]

[[deviations]]
what = "`path_not_found` takes a third argument, `is_json`, where the finding's fix names only the file and the path"
why = "the message must name the right verb, and the file's extension cannot settle it: `json get` reads a file of any extension but `.toml`. Going by extension would keep two arguments but offer the TOML verbs for such a file"
means = "`path_not_found(file, path)`"

[[provides]]
symbol = "convert::path_not_found"
path = "tomlctl/src/convert.rs"
use = "the `not_found` refusal of a dotted path that holds nothing in a file, with the TOML or JSON verbs to look further"
changed = ""

[[provides]]
symbol = "io::verify_before_write"
path = "tomlctl/src/io.rs"
use = "a writer's `--verify-integrity` check, made inside the lock and before the read; a missing target passes"
changed = ""

[[provides]]
symbol = "io::is_not_found"
path = "tomlctl/src/io.rs"
use = "whether an error carries the `not_found` tag"
changed = ""

[[provides]]
symbol = "io::with_exclusive_lock, io::with_exclusive_lock_in, io::with_shared_lock"
path = "tomlctl/src/io.rs"
use = "hold a store's lock around a read or a write"
changed = "a target under folders not made yet has the same lock before and after they are made, and a relative and an absolute spelling of it share that lock"

[[reuse]]
need = "canonical form of a path that may not exist yet"
found = "tomlctl/src/io.rs canonical_anchored"
did = "called"

[[reuse]]
need = "integrity check before a JSON write"
found = "tomlctl/src/io.rs verify_before_write"
did = "called"

[[reuse]]
need = "integrity options from the command's flags"
found = "tomlctl/src/cli/dispatch.rs read_integrity_opts and write_integrity_opts"
did = "called"

[[reuse]]
need = "tell a missing file from another read failure"
found = "tomlctl/src/io.rs is_not_found"
did = "called"

[[reuse]]
need = "read a JSON value from a flag"
found = "tomlctl/src/io.rs read_json_value_from_arg"
did = "called"

[[reuse]]
need = "the locked read, edit and write of a JSON document"
found = "tomlctl/src/io.rs mutate_doc_conditional"
did = "followed"

[[reuse]]
need = "refuse a dotted path that holds nothing"
found = ""
did = "new"

[[tangential]]
kind = "defect"
area = "tomlctl/src/json.rs"
summary = "`json set --dry-run` and `json unset --dry-run` accept `--verify-integrity` and ignore it"
why = "a rehearsal reports a change that the live write would refuse over a sidecar mismatch"
proposal = "call `verify_before_write` before the read in `dry_run_set` and `dry_run_unset`"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 82"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast -E 'test(/^json::/) | test(get_borrowed_and_owned) | test(lock_path)'"
result = "pass"
```

## What changed

- `tomlctl/src/io.rs`: `lock_path_in` makes the target absolute and keys the lock on its
  `canonical_anchored` form. `verify_before_write` and `is_not_found` are visible to the crate. A new
  unit test reaches a folder beside the test binary by a relative path, so no working directory is
  changed.
- `tomlctl/src/json.rs`: `json set` and `json unset` share one `mutate_json`, which guards, verifies,
  reads, edits, rechecks and writes. All reads go through `read_json_file`, or `read_json_or_empty`
  where a missing file counts as `{}`. `verify_sidecar_if_requested` is gone.
- `tomlctl/src/convert.rs`: `path_not_found` added.
- `tomlctl/src/cli/dispatch.rs`: both readers of `get` use it, and `json set` is passed on unchanged.
- `claude/skills/tomlctl/references/flow.md`: the `not_found` row names `get` and `json get`.
- Tests: the three the accept checks name. The missing-path check is a test of its own in
  `integration.rs`, beside the reader-parity test that already pinned the wording.

## What users see

- `tomlctl get` on an absent path has kind `not_found` and names the file. Its text now says "with no
  path" where it said "with no --path", a flag that does not exist.
- `tomlctl json get` on an absent path uses the fuller wording and offers `tomlctl json get <file> ''`.
- `json set --verify-integrity` creates a missing file. On an existing one the check runs before the
  read, so a file that is both changed and malformed is refused as `integrity`, not `parse`.
- A malformed `json set --json` value is no longer repeated in the error.

`backlog add --json` still reads its value in two steps; that caller belongs to another task.
