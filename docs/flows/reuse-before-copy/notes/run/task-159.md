Status: done — add, edit and seen store tags and evidence without outer spaces or blanks, through one function

```toml run-note
files_touched = ["tomlctl/src/backlog/fields.rs", "tomlctl/src/backlog/seen.rs", "tomlctl/src/backlog/edit.rs", "tomlctl/src/backlog/add.rs", "tomlctl/tests/backlog_edit.rs"]

[[provides]]
symbol = "backlog::fields::settled_entries"
path = "tomlctl/src/backlog/fields.rs"
use = "the entries a backlog list field stores: outer spaces off, blank ones dropped"
changed = ""

[[provides]]
symbol = "backlog edit --add-tag, --remove-tag, --add-evidence and their batch keys"
path = "tomlctl/src/backlog/edit.rs"
use = "amend an item's tags and evidence"
changed = "an added entry is stored without its outer spaces and a blank one is not stored; a removal matches a stored tag whatever outer spaces either carries, so adding `x` and removing ` x ` in one call leaves neither"

[[provides]]
symbol = "backlog seen --tag, --evidence and their batch keys"
path = "tomlctl/src/backlog/seen.rs"
use = "add tags and evidence with a repeat"
changed = "an entry is stored without its outer spaces, so ` ci ` no longer lands beside `ci`"

[[provides]]
symbol = "backlog::add::settle_kind"
path = "tomlctl/src/backlog/add.rs"
use = "a caller's kind as stored, with the tag and advisory for an unknown one"
changed = "outer spaces are ignored: ` debt ` is the kind `debt`, where it was `unsorted` tagged ` debt `, and an unknown kind's tag carries none"

[[reuse]]
need = "trim list entries and drop blank ones"
found = "tomlctl/src/backlog/fields.rs Given::settled"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 159"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --lib -E 'test(/^backlog::/)'"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check < tomlctl/src/backlog/add.rs"
result = "pass"
```

## What changed

- `backlog/fields.rs`: the list half of `Given::settled` is now `settled_entries`, which `settled` calls, so `add` and the replacing forms of `edit` go through it as before.
- `backlog/seen.rs`: its own `said` is gone; the flag and batch forms call `settled_entries`.
- `backlog/edit.rs`: added entries go through `settled_entries`. A call that adds only blanks is still accepted and reports `changed: false`; the amendment is then skipped, so the empty tag list a capture stores is not dropped. Removals compare without outer spaces.
- `backlog/add.rs`: `settle_kind` trims the word. An unknown `--kind` becomes a tag, and that path kept its spaces.
- `tests/backlog_edit.rs`: three tests, covering the storing by flag and by batch row, the removal of a stored spaced tag, and the blank-only call.

An entry already stored with outer spaces keeps them. Adding `ci` where ` ci ` is stored therefore puts `ci` beside it, in every verb; removing `ci` in one call and adding it in the next respells it.

## Request

Q16: `tomlctl/src/backlog/add.rs`, granted.
