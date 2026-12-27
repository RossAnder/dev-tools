Status: done — precedent paths lose surrounding punctuation, and review schedule writes entries through the parser's module

```toml run-note
files_touched = ["tomlctl/src/tasks/precedent.rs", "tomlctl/src/review/schedule.rs"]

[[provides]]
symbol = "tasks::precedent::entry"
path = "tomlctl/src/tasks/precedent.rs"
use = "write a precedent entry that parse reads back"
changed = ""

[[provides]]
symbol = "tasks::precedent::parse"
path = "tomlctl/src/tasks/precedent.rs"
use = "read a precedent entry's use word, path and symbol"
changed = "a quoted path ends at its closing backtick, and an unquoted one loses a leading ( and a trailing full stop, unmatched ) or 's"

[[reuse]]
need = "writing a precedent entry"
found = "tomlctl/src/tasks/precedent.rs parse; tomlctl/src/review/schedule.rs precedent"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 34"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- tasks::precedent::"
result = "pass"
```

## What changed

`tomlctl/src/tasks/precedent.rs`: added `Use::word` and `entry`, and `parse` matches the use word against `Use::word`. `target` reads a backtick-quoted path up to the closing backtick, with a `::symbol` from inside the span or directly after it. Unquoted words go through `unpunctuated`. The module header says it also writes the entry. New table rows and a round-trip test.

`tomlctl/src/review/schedule.rs`: `precedent` builds its entry with `entry`.

Two points where the finding's fix needed narrowing so no other result changes:

- A trailing `)` is trimmed only when it has no matching `(` in the word, so `src/a.rs::fetch()` keeps its symbol as `fetch()`.
- In an entry with no use word, a word without a slash that ends in a full stop is still prose, so `e.g.` gives no path once its dot is trimmed. `render.sh.` alone gives no path, as before.

What users of `parse` (`plan check` and glimpse's source links) see changed: punctuated paths now name the file.
