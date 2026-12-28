Status: done — a stamped owner entry names the function its worker recorded, from a `[[provides]]` entry's `owns` or the file's only entry

```toml run-note
files_touched = [
  "tomlctl/src/plan/run_note.rs",
  "tomlctl/src/plan/schema.rs",
  "tomlctl/src/tasks/update.rs",
  "tomlctl/tests/owners.rs",
  "tomlctl/tests/plan_run_records.rs",
  "claude/skills/tomlctl/references/plan-run.md",
  "claude/skills/tomlctl/references/plan-store.md",
  "claude/skills/tomlctl/references/owners.md",
]

[[provides]]
symbol = "Provides::owns"
path = "tomlctl/src/plan/schema.rs"
use = "the concern a provides entry of a recorded attempt answers, empty for none"
changed = "a plan store holding one is stamped schema version 14, which older binaries refuse"

[[provides]]
symbol = "OWNS_SCHEMA_VERSION"
path = "tomlctl/src/plan/schema.rs"
use = "the newest plan store stamp; the next added shape goes above it in write_version"
changed = ""

[[provides]]
symbol = "record_owners"
path = "tomlctl/src/tasks/update.rs"
use = "record the owners of stamped rows, each with the symbol its task's latest attempt gives"
changed = "an owner entry written by a commit stamp may now carry a symbol"

[[reuse]]
need = "compare two concerns whatever their spacing and letter case"
found = "tomlctl/src/convert.rs same_text"
did = "called"

[[reuse]]
need = "compare a provides path with an owner's file"
found = "tomlctl/src/generated.rs path_key"
did = "called"

[[reuse]]
need = "fold a symbol to the one line the owner record takes"
found = "tomlctl/src/convert.rs one_line"
did = "called"

[[reuse]]
need = "read the flow's plan store, taking an unreadable one as none"
found = "tomlctl/src/tasks/remove.rs plan_records_naming, over plan::store::load"
did = "followed"

[[reuse]]
need = "find a task's latest attempt"
found = "tomlctl/src/plan/view/usable.rs built, an inline rfind over the attempts"
did = "followed"

[[tangential]]
kind = "debt"
area = "claude/skills/tomlctl/references/tasks-write.md"
summary = "The `tasks update` paragraph on what a commit stamp records in the owner record does not mention `symbol`"
why = "A reader of that page alone does not learn that a stamp fills the function; owners.md says it"
proposal = "Add one clause there linking to owners.md#writers-and-readers"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 2"
result = "pass"
```

## What changed

- `run_note.rs`: a `[[provides]]` entry takes the optional `owns`. Without it the entry reads as before.
- `schema.rs`: `Provides` carries `owns`, written only when it is not empty. A store holding one is
  stamped 14; one holding none keeps the stamp it had.
- `tasks/update.rs`: `record_owners` reads the flow's plan store once, and only when a stamped row owns
  something. A store that is missing, broken or too new gives no symbol and the stamp goes through.
- When several entries on the file name the same concern, the first is taken. The fallback to the
  file's only entry holds even if that entry's `owns` names some other concern, as the spec words it,
  so a slightly misworded `owns` still gives its function.
- When no symbol is found, one already recorded on the same file stays: that is how the owner record
  treats an empty symbol.
- Tests: two in `tests/owners.rs`, one in `tests/plan_run_records.rs`.
- The three reference pages describe the key, the stamp and where the symbol comes from.
