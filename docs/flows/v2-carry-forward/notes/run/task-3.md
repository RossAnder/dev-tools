Status: done — the worker view names the five closest unfinished neighbours and keeps only the finished tasks and owners that bear on the row

```toml run-note
files_touched = [
  "tomlctl/src/plan/view/usable.rs",
  "tomlctl/src/plan/holders.rs",
  "tomlctl/src/concern_owners.rs",
  "tomlctl/src/convert.rs",
  "tomlctl/src/plan/page.rs",
  "tomlctl/tests/plan_view.rs",
  "claude/skills/tomlctl/references/plan.md",
  "claude/skills/tomlctl/references/owners.md",
]

[[deviations]]
what = "a path with no extension matches a file of any kind under the same top folder, where the task text compares extensions only"
why = "a row may hold a folder, which has no extension, and would otherwise lose every finished neighbour. Asking the file system what each path is was the alternative, and costs a read per path."
means = ""

[[provides]]
symbol = "convert::telling_words"
path = "tomlctl/src/convert.rs"
use = "the words of a text that say what it is about, in lower case"
changed = ""
owns = "the telling words of a text"

[[provides]]
symbol = "holders::unfinished_beside"
path = "tomlctl/src/plan/holders.rs"
use = "the unfinished rows of a task's milestone that neither wait on it nor are waited on by it, by id"
changed = ""

[[provides]]
symbol = "concern_owners::near"
path = "tomlctl/src/concern_owners.rs"
use = "the recorded owners a task's files do not touch, gathered by owner file"
changed = "ordered by the latest entry only, no longer by folder; the worker view sorts them by shared words"

[[provides]]
symbol = "concern_owners::top_folder"
path = "tomlctl/src/concern_owners.rs"
use = "the first folder of a path key, none for a path at the root"
changed = ""

[[reuse]]
need = "the telling words of a text"
found = "tomlctl/src/plan/page.rs telling_words"
did = "extended"

[[reuse]]
need = "the unfinished rows that can run beside a task"
found = "tomlctl/src/plan/holders.rs holder and closure"
did = "extended"

[[reuse]]
need = "the owners a task's files do not touch"
found = "tomlctl/src/concern_owners.rs near"
did = "extended"

[[reuse]]
need = "the top folder of a path, letter case folded"
found = "tomlctl/src/concern_owners.rs top_folder and tomlctl/src/generated.rs path_key"
did = "called"

[[reuse]]
need = "how close two texts are by the rarity of the words they share"
found = ""
did = "new"

[[tangential]]
kind = "debt"
area = "tomlctl/README.md"
summary = "the `plan_view_usable` row still describes the section as needs, done milestone siblings and the owners near the task's files"
why = "it leaves out the unfinished neighbours, and owners are now chosen by shared words"
proposal = "reword the row to match `plan view` in claude/skills/tomlctl/references/plan.md"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 3"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^plan_view::/) | test(/concern_owners::/) | test(/holders::/) | test(/plan::page::/) | test(/convert::/)'"
result = "pass"
```

## What changed

- `tomlctl/src/convert.rs`, `tomlctl/src/plan/page.rs`: `telling_words` moved to `convert`; the page calls it there.
- `tomlctl/src/plan/holders.rs`: the filter inside `holder` became `unfinished_beside`, which `holder` and the worker view both use. `holder` behaves as before.
- `tomlctl/src/concern_owners.rs`: `near` lost its order by folder and keeps its Markdown rule; `Owner::symbol` and `top_folder` are visible to the crate.
- `tomlctl/src/plan/view/usable.rs`: the new `Planned beside this task` list, the filter and the one-line form for finished rows, and the five closest owner files. Closeness is rounded to millionths, so equal sums tie whatever order they were added in.
- `tomlctl/tests/plan_view.rs`: new tests for the planned, finished and closest-first lists; the owner tests now expect five files. Three older tests were adapted to the new rules.
- `claude/skills/tomlctl/references/plan.md`, `owners.md`: the section as it now prints.

## Measured

On 2026-12-29, over the 52 tasks of milestone C of `reuse-before-copy`, the installed binary against `target/debug/tomlctl`, in characters:

- The whole `What you can use` section goes from a median of 27.8 KB to 13.6 KB, and the largest from 28.9 KB to 18.8 KB.
- The finished list alone has a median of 11.0 KB, with a median of 5 rows in full and 28 by name. The row counts match the plan's; its size estimate of about 6 KB is not met. The names are printed uncut and with their module path, since the constraint asks for the names. Cutting each one-line entry at 200 characters would save about 1.9 KB at the median, and dropping module paths about 1.2 KB.

With no shared words at all, the owner list still prints five files, the latest recorded first, as the task text asks.
