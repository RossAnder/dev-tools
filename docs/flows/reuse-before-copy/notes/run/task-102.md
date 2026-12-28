Status: done — the proof's row is now found through `Store::find`

```toml run-note
files_touched = ["tomlctl/src/plan/gate/list.rs"]

[[reuse]]
need = "find a task row by id"
found = "tomlctl/src/tasks/schema.rs find"
did = "called"

[[tangential]]
kind = "defect"
area = "tomlctl/src/plan/gate/list.rs"
summary = "Two refusal messages in the uncommitted tree lost a space: `--narrow{round}` in narrow_unfiltered and `--base`needs in base_list"
why = "The gate list prints these messages, and the committed text has the space in both"
proposal = "Restore `--narrow {round}` and put a space between `--base` and needs before this milestone's commit"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 102"
result = "pass"
```

## What changed

`tomlctl/src/plan/gate/list.rs`, in `owned_commands`: the loop over `full.proofs` looks the row up with `tasks.find(u32::try_from(task).ok()?)`. A task number that does not fit a `u32` names no row, as before.

The file already held another task's uncommitted edits, which were left as they are, the two messages above included.
