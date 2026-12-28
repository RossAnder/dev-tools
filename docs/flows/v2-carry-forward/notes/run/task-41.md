Status: done — folder holders see finished neighbours, stamps drop symbols the file lacks, and the owner reads show the symbol and stale mark

```toml run-note
files_touched = [
  "tomlctl/src/plan/view/usable.rs",
  "tomlctl/tests/plan_view.rs",
  "tomlctl/src/tasks/update.rs",
  "tomlctl/src/concern_owners.rs",
  "tomlctl/tests/owners.rs",
  "claude/skills/tomlctl/references/owners.md",
  "claude/skills/implement-engine/references/shared-code.md",
  "claude/skills/plan-engine/references/write-and-prove.md",
  "claude/skills/plan-engine/references/open-and-challenge.md",
  "claude/agents/plan-investigator.md",
]

[[deviations]]
what = "The challenger's owner command filters with `--where stale=false` and prints no stale mark, in place of printing the mark and telling the planner to drop marked lines by hand."
why = "The output is pasted into a blind prompt, so a filter leaves stale entries out without a manual step. It costs nothing to undo."
means = "the detail's template with `(stale: {stale})` in open-and-challenge.md section 4"

[[deviations]]
what = "The two template changes asked for the same reads are joined as `{concern}: {owner} {symbol} (stale: {stale})`. An entry with no symbol prints two spaces before the mark."
why = "One finding adds the symbol and the other the mark to the same command."
means = "the two separate templates in the detail"

[[provides]]
symbol = "concern_owners::file_holds_symbol"
path = "tomlctl/src/concern_owners.rs"
use = "whether an owner's file holds a symbol, for a symbol not yet recorded"
changed = ""

[[provides]]
symbol = "How far to fold in old copies"
path = "claude/skills/implement-engine/references/shared-code.md"
use = "what happens to an old copy, by who holds its file"
changed = "a file held only by a task that waits on the asker, or that the asker waits on, is now asked for"

[[provides]]
symbol = "Choosing the home"
path = "claude/skills/implement-engine/references/shared-code.md"
use = "where the kept version lives"
changed = "the whole-record command also prints the symbol and whether the entry is stale"

[[reuse]]
need = "whether one path claim covers another"
found = "tomlctl/src/plan/claims.rs overlaps_folded"
did = "called"

[[reuse]]
need = "whether an owner's file holds a symbol"
found = "tomlctl/src/concern_owners.rs Owner::holds_symbol"
did = "extended"

[[tangential]]
kind = "debt"
area = "claude/skills/review-lenses/lenses/duplication.md"
summary = "The duplication lens's **Check the owner record** command still prints `{concern}: {owner}` alone, without the symbol or the stale mark."
why = "A reviewer is pointed at a file and not the function, and cannot tell an entry whose file is gone."
proposal = "Use `{concern}: {owner} {symbol} (stale: {stale})` there too."

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 41"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^plan_view::usable_/) | test(/^owners::/)'"
result = "pass"
```

## What changed

- `tomlctl/src/plan/view/usable.rs`: `share_a_kind` also counts two paths where one owns the other, so a row holding a top-level folder sees finished rows inside it, and the reverse. The command after the five closest owners prints the symbol.
- `tomlctl/src/concern_owners.rs`: the read and search in `Owner::holds_symbol` is now `file_holds_symbol`, which both callers use. Present users see no change.
- `tomlctl/src/tasks/update.rs`: a commit stamp passes a symbol on only when the owner's file holds it. Otherwise it gives none, which keeps a symbol already held for the same file.
- `tomlctl/tests/plan_view.rs`: the folder test covers both directions, and a new test covers the tenth-of-the-tasks threshold at 29 and 30 tasks.
- `tomlctl/tests/owners.rs`: the stamped fixture writes `src/dates.rs`, with cases for a list given as a symbol and for a name the file does not hold.
- `owners.md`: the example prints the symbol, and the writers paragraph covers a symbol the file does not hold.
- `shared-code.md`: the second row of the old-copies table names only holders that could run beside the asker. The whole-record command prints the symbol and the mark.
- `write-and-prove.md`: the owner command prints the symbol and the mark, with a sentence on stale entries. The rule on putting a case in an existing test asks for a forward check beside it.
- `open-and-challenge.md`: the challenger's owner lines leave out stale entries and print the symbol.
- `plan-investigator.md`: the owner command prints the symbol and the mark.

The 27 tests run by hand passed; the task check does not select them. After that run only a doc comment in `update.rs` changed, and the task check ran again after it.
