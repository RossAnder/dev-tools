Status: done — an owner entry can name its function, type or heading, and `owners list` marks one whose file or symbol is gone

```toml run-note
files_touched = [
  "tomlctl/src/concern_owners.rs",
  "tomlctl/src/plan/view.rs",
  "tomlctl/src/plan/view/usable.rs",
  "tomlctl/src/tasks/update.rs",
  "tomlctl/src/review/reconcile.rs",
  "tomlctl/tests/owners.rs",
  "tomlctl/tests/plan_view.rs",
  "claude/skills/tomlctl/references/owners.md",
  "tomlctl/src/anchor.rs",
  "tomlctl/src/review/anchor.rs",
  "tomlctl/src/cli/types/owners.rs",
]

[[provides]]
symbol = "anchor::symbol_occurs"
path = "tomlctl/src/anchor.rs"
use = "whether a file's bytes still hold a symbol, by its last segment or the file's own name"
changed = "moved here from the review verb; a symbol with whitespace is looked up whole"

[[provides]]
symbol = "anchor::searched_text"
path = "tomlctl/src/anchor.rs"
use = "the part of a symbol that is looked for in a file, for a message that names it"
changed = ""

[[provides]]
symbol = "NewOwner"
path = "tomlctl/src/concern_owners.rs"
use = "a row to record in the owner record, with `symbol` empty for none"
changed = "has a `symbol` field; empty keeps the held symbol while the owner path is unchanged"

[[provides]]
symbol = "Owner::shown"
path = "tomlctl/src/concern_owners.rs"
use = "print an owner entry as `path::symbol`, or the path alone when the symbol is gone"
changed = ""

[[provides]]
symbol = "concern_owners::near"
path = "tomlctl/src/concern_owners.rs"
use = "the recorded owners a task's files do not touch, gathered by owner file"
changed = "each gathered owner holds its entries, no longer only their concerns"

[[reuse]]
need = "look a symbol up in a file as a whole word, by its last segment"
found = "tomlctl/src/review/anchor.rs symbol_occurs"
did = "extended"

[[reuse]]
need = "read and check the keys of an owner row"
found = "tomlctl/src/concern_owners.rs ownership"
did = "extended"

[[reuse]]
need = "whole-word match of a symbol"
found = "tomlctl/src/anchor.rs symbol_regex"
did = "called"

[[reuse]]
need = "tell whether two owner paths are the same"
found = "tomlctl/src/generated.rs path_key"
did = "called"

[[reuse]]
need = "print an owner's path with its symbol"
found = ""
did = "new"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 1"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/anchor/) or test(/concern_owners::/) or test(/^owners::/) or test(/^plan_view::.*owner/)'"
result = "pass"
```

## What changed

- `anchor.rs`: holds the lookup both callers share. `review/anchor.rs` keeps only its own rule, that a
  symbol with whitespace is a label and passes unseen. Its unit tests of the segment cut and of the
  file's own name moved with the code.
- `concern_owners.rs`: the `symbol` key, its check (one non-blank line), the keep-or-drop rule on a
  write, and `symbol` and `stale` in the listing. `schema_version` stays 1.
- `plan/view.rs` and `plan/view/usable.rs`: both owner lists print `path::symbol` while the file holds
  the symbol. Nearby owners join concerns only under the same printed text; the limit still counts files.
- `tasks/update.rs` and `review/reconcile.rs`: give an empty `symbol`.
- `owners.md` and the `owners` help text say all of this.

## Choices the spec left open

- A heading is looked up whole, never cut at a `.` or `/` inside it. Cutting would let its last few
  words stand for it.
- "The owner path is unchanged" is judged by `path_key`, as every other owner match is, so `./` and
  letter case do not count as a change.
- A blank `symbol` is refused, like a blank `concern`. A symbol can therefore only be dropped alone by
  removing the entry and adding it again, which `owners.md` says.
- A file that exists but cannot be read counts as not holding its symbol, so its entry lists as stale.
