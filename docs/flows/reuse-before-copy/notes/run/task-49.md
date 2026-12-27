Status: done — the worker view lists every recorded owner nearest first, and a test holds a need of the same milestone to one listing

```toml run-note
files_touched = [
  "tomlctl/tests/plan_view.rs",
  "tomlctl/src/concern_owners.rs",
  "tomlctl/src/plan/view/usable.rs",
  "claude/skills/tomlctl/references/owners.md",
  "claude/skills/tomlctl/references/plan.md",
]

[[provides]]
symbol = "concern_owners::near"
path = "tomlctl/src/concern_owners.rs"
use = "the recorded owners a set of files does not touch, nearest first"
changed = "takes no root, leaves no far owner out, and orders by shared leading folders, then newest first"

[[reuse]]
need = "count the leading folders two paths share"
found = ""
did = "new"

[[reuse]]
need = "compare paths with letter case folded"
found = "tomlctl/src/generated.rs path_key"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 49"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^plan_view::usable_/) | test(/concern_owners::tests::/)'"
result = "pass"
```

## What changed

- `tomlctl/src/concern_owners.rs`: `near` returns every entry `touched` leaves out, sorted by the most leading folders its owner shares with one of the files, letter case folded, and among equals the later in the record first. `top_folder`, the `root` parameter and the `is_folder` import are gone. A private `shared_folders` counts equal leading segments. It needs no file system, because entries equal to, holding or inside a file are already left out, so every shared segment is a folder. The unit test is renamed and covers depth, letter case, several files and the tie order.
- `tomlctl/src/plan/view/usable.rs`: the one caller drops `root`, and the module header says the new order. The cut at forty is unchanged, so the last line now counts every owner not shown.
- `tomlctl/tests/plan_view.rs`: `usable_need_of_the_same_milestone_is_listed_once` is added. In the forty-owner test the long concern now stands late in the record, and the owner in another folder stands last, so the test shows that nearness outranks newness. A second task, in a folder with no owner, still lists owners.
- `owners.md` and `plan.md`: both state the new order.

The list's heading stays `Recorded owners nearby`, since the finding does not name it, though the list can now hold owners from other folders.

The 21 tests run by hand passed. The new test for F122 was not tried against code with the `shown` filter removed.

The accept check is the gate's to run.
