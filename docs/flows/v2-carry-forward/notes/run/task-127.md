Status: done — the checks a fix row is minted with are written and recognised in review/schedule.rs, and the plan files call it

```toml run-note
files_touched = ["tomlctl/src/review/schedule.rs", "tomlctl/src/review/mod.rs", "tomlctl/src/plan/emit.rs", "tomlctl/src/plan/check.rs", "tomlctl/src/plan/task_check.rs"]

[[provides]]
symbol = "review::is_anchor_check"
path = "tomlctl/src/review/schedule.rs"
use = "whether a command is a finding's anchor check, with or without --gone"
changed = "plan emit launch-args also recognises an anchor premise written with extra spaces"

[[provides]]
symbol = "review::is_gone_check_of"
path = "tomlctl/src/review/schedule.rs"
use = "whether a check is a given anchor check with --gone added"
changed = "plan check also pairs the two when their spacing differs, so it no longer warns plan/probe-absent there"

[[provides]]
symbol = "review::is_reproduce_status"
path = "tomlctl/src/review/schedule.rs"
use = "whether a command is the milestone-wide reproduce check"
changed = ""

[[reuse]]
need = "recognise the reproduce check by its words"
found = "tomlctl/src/plan/task_check.rs is_reproduce_status"
did = "extended"

[[reuse]]
need = "recognise the anchor check and its --gone form"
found = "tomlctl/src/plan/emit.rs ANCHOR_CHECK and tomlctl/src/plan/check.rs premise_is_negative_control"
did = "extended"

[[reuse]]
need = "let the plan module call into the review module"
found = "tomlctl/src/review/mod.rs reproduce_state"
did = "followed"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 127"
result = "pass"
```

## What changed

- `tomlctl/src/review/schedule.rs`: one constant holds the opening words of each check. The functions that write the checks and those that recognise them both read it, so a rewording reaches both. The minted text is unchanged. `minted_checks_are_recognised` builds a defect row and a removal row through the same code `review schedule` uses, and reads their checks back.
- `tomlctl/src/review/mod.rs`: re-exports the three recognisers beside `reproduce_state`.
- `tomlctl/src/plan/emit.rs`: `own_anchor_work` calls `is_anchor_check`; its own literal is gone.
- `tomlctl/src/plan/check.rs`: `premise_is_negative_control` keeps the rule that the premise is checked at base, and leaves the comparison of the two commands to `is_gone_check_of`.
- `tomlctl/src/plan/task_check.rs`: `is_reproduce_status` moved out to the home.

Every command in the minted form that was recognised before still is. The words are now compared without regard to spacing, which only adds commands that are recognised.
