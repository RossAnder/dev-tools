Status: done — the three short copies of the owner record command print the function and the stale mark

```toml run-note
files_touched = [
  "claude/skills/tomlctl/references/owners.md",
  "claude/skills/review-lenses/lenses/duplication.md",
  "claude/skills/tomlctl/references/plan.md",
  "tomlctl/src/plan/view/usable.rs",
  "tomlctl/tests/plan_view.rs",
]

[[provides]]
symbol = "the example that lists the record"
path = "claude/skills/tomlctl/references/owners.md"
use = "list the owner record in short form, with the function and the stale mark"
changed = "the example now prints (stale: true|false) after each entry"
owns = "the command that lists the owner record in short form"

[[provides]]
symbol = "owner_lines"
path = "tomlctl/src/plan/view/usable.rs"
use = "offer the command that lists the owner files the worker view leaves out"
changed = "the offered command now prints the stale mark"

[[reuse]]
need = "the short-form command that lists the owner record"
found = "claude/skills/tomlctl/references/owners.md: the example that lists the record"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 56"
result = "pass"
```

## What changed

- `claude/skills/review-lenses/lenses/duplication.md`, `claude/skills/tomlctl/references/owners.md`, `tomlctl/src/plan/view/usable.rs` (`owner_lines`): the command uses `{concern}: {owner} {symbol} (stale: {stale})`.
- `claude/skills/tomlctl/references/plan.md`: the `Finished beside this task` item says that a row also counts when a file or folder it holds covers one of the task's own, or the other way round.
- `tomlctl/tests/plan_view.rs`: the two assertions that spell the command follow it.

What a present user sees differently: the duplication lens's listing now shows each entry's function and stale mark, and the worker view's offered command shows them too. An entry with no recorded symbol prints two spaces before `(stale: ...)`.
