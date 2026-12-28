Status: done — run notes read a code fence by the rule in tasks/markdown.rs, at any indent

```toml run-note
files_touched = ["tomlctl/src/tasks/markdown.rs", "tomlctl/src/plan/run_note.rs"]

[[provides]]
symbol = "tasks::markdown::opens_fence"
path = "tomlctl/src/tasks/markdown.rs"
use = "read a line as an opening code fence at any indent: marker, width and info string"
changed = "now visible to the crate, and returns the info string too"

[[provides]]
symbol = "tasks::markdown::closes_fence"
path = "tomlctl/src/tasks/markdown.rs"
use = "test whether a line closes a fence of a given marker and width"
changed = ""

[[reuse]]
need = "read an opening and a closing code fence"
found = "tomlctl/src/tasks/markdown.rs opens_fence"
did = "extended"

[[reuse]]
need = "skip fenced lines while scanning prose"
found = "tomlctl/src/tasks/markdown.rs FenceState"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 199"
result = "pass"
```

## What changed

- `tomlctl/src/tasks/markdown.rs`: `opens_fence` also returns the info string; it and `closes_fence` are `pub(crate)`. `FenceState` reads text as before.
- `tomlctl/src/plan/run_note.rs`: `fence_open` and `fence_closes` are gone. `find_block` calls the two shared functions, and the prose `TANGENTIAL:` scan uses `FenceState`. Added the test `a_block_in_a_nested_list_is_found`.

The messages for a misplaced or never closed block are unchanged.

## What a present user sees changed

This covers run notes and the other notes read through `find_block` (critique, duplicate check, note sources). Each change applies only to a fence indented by more than three spaces, or by a tab:

- Such a fence now opens a block, so a block in a nested list is found.
- Such a line inside a block's body now closes it. A TOML multi-line string that quotes an indented fence would cut the block short.
- Such a fence that is never closed, as in an indented code sample, now hides the lines after it: a later block, or later `TANGENTIAL:` lines.

A search of the Markdown under `docs/flows` found no line indented that far that starts with a fence.
