Status: done — a finding class is read only from the `class` line of a `Finding` literal, found by one shared search

```toml run-note
files_touched = ["tomlctl/src/cli/dispatch/tests/finding_classes.rs"]

[[provides]]
symbol = "finding_sites"
path = "tomlctl/src/cli/dispatch/tests/finding_classes.rs"
use = "find each `Finding` literal in a source body, with the line of its `class` field"
changed = ""

[[provides]]
symbol = "tail_after"
path = "tomlctl/src/cli/dispatch/tests/finding_classes.rs"
use = "the text after a name and its bracket, where the name is a whole identifier"
changed = "was `call_tail`, which took a helper's name and added the `(` itself"

[[reuse]]
need = "find a `Finding` literal and its `class` line"
found = "tomlctl/src/cli/dispatch/tests/finding_classes.rs unresolved_sites"
did = "extended"

[[reuse]]
need = "match a whole type name, not the tail of a longer one"
found = "tomlctl/src/cli/dispatch/tests/finding_classes.rs call_tail"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 62"
result = "pass"
```

## What changed

`tomlctl/src/cli/dispatch/tests/finding_classes.rs`, a test file; no shipped code changed.

- The search inside `unresolved_sites` moved into `finding_sites`, and `classes_in` now reads
  literals from its result, so both scans see the same sites.
- The shared search is stricter than the old one in two ways. A type whose name only ends in
  `Finding` no longer counts, for which `call_tail` became `tail_after`. A signature line holding
  `-> Finding {` no longer counts, since another record at the top of that function's body could
  have been read as the `Finding`.
- The new test `a_class_key_of_another_record_is_no_finding_class` covers another record with and
  without a `severity:` line, before, after and inside a function returning a `Finding`. Before the
  parser changed it failed with the "no severity resolves" panic.

The class set over `src/tasks` and `src/plan` is unchanged: the parity tests, which compare it with
the documented tables in both directions, pass with the tables untouched. The existing tests are
unedited, and the places that bind the value to a local first are left as they were.

One limit remains. The `class` line is still looked for within eight lines of the literal's opening,
by text and not by matching braces, as `unresolved_sites` did before. A record nested in a `Finding`
ahead of its own `class` field would be read in its place. No source does that today.
