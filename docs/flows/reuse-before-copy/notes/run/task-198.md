Status: done — a design file at any depth below `design/` is listed and read, by one walk that the plan digest and glimpse's change scan now share

```toml run-note
files_touched = ["tomlctl/src/plan/authored.rs", "tomlctl/src/plan/target.rs", "tomlctl/src/lib.rs", "glimpse/src/source/scan.rs"]

[[provides]]
symbol = "plan::authored::design_files"
path = "tomlctl/src/plan/authored.rs"
use = "every `.md` path at any depth below a flow's `design/`, entering no linked folder below it"
changed = ""

[[provides]]
symbol = "authored_list, authored_read"
path = "tomlctl/src/lib.rs"
use = "list and read a flow's authored files"
changed = "design files in subfolders are listed and can be read, with their path below `design/` without `.md` as id; a missing design file is refused with the words `is absent from flow ... or lies behind a linked folder`"

[[provides]]
symbol = "authored_paths"
path = "tomlctl/src/lib.rs"
use = "the paths `authored_list` could carry, without opening a file, for a caller that stats them for changes"
changed = ""

[[reuse]]
need = "walk the design folder at any depth"
found = "tomlctl/src/plan/target.rs design_files"
did = "extended"

[[reuse]]
need = "the files glimpse stats to notice a changed listing"
found = "glimpse/src/source/scan.rs markdown_stats, a third walk of the same folders"
did = "extended"

[[tangential]]
kind = "debt"
area = "glimpse/CLAUDE.md"
summary = "The `docs/flows` watch-scope bullet says the authored feed stats only the `.md` files directly in `design`; it now stats them at any depth"
why = "An agent working on glimpse would be told the wrong set of watched files"
proposal = "Replace the bullet's last sentence with the text under `For the user to approve` in this note"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 198"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path glimpse/Cargo.toml -E 'test(authored)'"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(authored) or test(plan::target::)'"
result = "pass"
```

## What changed

- `tomlctl/src/plan/authored.rs`: `design_files` moved here from `plan/target.rs`. `candidates` calls it, and `classify` takes a design path of any depth, still refusing `..`, a backslash and a colon. `read` also refuses a design path the walk does not find, because a path through a linked folder inside the flow would otherwise open although it is never listed. `paths` gives the listing's paths without opening a file.
- `tomlctl/src/plan/target.rs`: its own walk is gone; the plan digest calls the one in `authored.rs`.
- `tomlctl/src/lib.rs`: `authored_paths`, a small facade function beside `authored_list`.
- `glimpse/src/source/scan.rs`: `markdown_stats` stats the paths `authored_paths` gives in place of its own walk. Without this a new or edited nested design file would not have refreshed glimpse. The existing scan test now also holds a nested design file.

A missing design folder still lists nothing. When `design/` itself is a link that stays inside the flow's directory, its files are still listed, as before; only linked folders below it are not entered.

## What glimpse will show that it did not

The Plan surface lists each `.md` file in a subfolder of `design/` as a design row, with an id such as `ui/keys`, opens it, and refreshes when one is added or edited. No flow in this repository has such a file today. glimpse links its own copy of tomlctl, so this needs `cargo xtask install glimpse`.

## Request Q18

- `glimpse/src/source/scan.rs`: granted.
- `tomlctl/src/lib.rs`: granted.
- `glimpse/CLAUDE.md`: denied, since a CLAUDE.md changes only on the user's own word. It was not edited.

## For the user to approve

In `glimpse/CLAUDE.md`, the last sentence of the bullet "`docs/flows` is a watch scope with its own miss streak" would become:

> The authored feed re-stats, on every scan, the markdown files `tomlctl::authored_paths` names under the viewed flow's `docs/flows/<slug>` (`brief.md`, the `.md` files at any depth below `design`, and those directly in `notes`, `notes/run` and `notes/settle`), since an in-place save moves no directory mtime.
