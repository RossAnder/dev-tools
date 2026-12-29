Status: done — part names are matched one way when carried, a carried blocker names the round that first said it, one helper reads a string field, and the design record says parts are carried

```toml run-note
files_touched = [
  "tomlctl/src/plan/critique.rs",
  "tomlctl/src/plan/page.rs",
  "tomlctl/tests/plan_critique.rs",
  "docs/flows/ui-design-path/design/records.md",
]

[[provides]]
symbol = "plan::critique::text_of"
path = "tomlctl/src/plan/critique.rs"
use = "read a string field of a stored critique, empty when absent"
changed = ""
owns = "reading a field of a stored critique"

[[provides]]
symbol = "plan::critique::list_of"
path = "tomlctl/src/plan/critique.rs"
use = "read a JSON value as a list, empty when it is none"
changed = ""

[[reuse]]
need = "read a string field or a list of a stored critique"
found = "tomlctl/src/plan/page.rs text_of and list_of"
did = "extended"

[[reuse]]
need = "tell whether two part names are the same"
found = "exact comparison in tomlctl/src/plan/critique.rs parts_of and wrong_parts"
did = "followed"

[[checks]]
command = "tomlctl plan task-check --slug backlog-batch --task 3"
result = "pass"
```

## What changed

- `tomlctl/src/plan/critique.rs`: `text_of` and `list_of` moved here from page.rs as `pub(super)`; `carry_blockers` and
  `carry_parts` use them in place of their closures. `carry_parts` compares part names exactly. `carry_blockers` keeps a
  `round-<r>` the earlier entry's `by` already holds.
- `tomlctl/src/plan/page.rs`: imports the two helpers.
- `tomlctl/tests/plan_critique.rs`: added `blocker_carried_twice_names_the_round_that_first_said_it`. It was not run
  against the code without the change.
- `docs/flows/ui-design-path/design/records.md`: the carry-over bullet names the parts.

What a reader of critique.json sees differently:

- A blocker carried more than once names in `by` the round that first said it, not the round before. One carried once
  reads as before.
- A part of the earlier round whose name differs from a newly named one only in what the old looser comparison ignored
  is now listed as a carried part beside the new one.

The source and record edits were first applied by a short script in the session scratchpad that replaced exact strings,
keeping line endings, rather than with the Edit tool.
