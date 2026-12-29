Status: done — one rule decides which milestone ids are taken, and `plan milestone add` refuses the rest

```toml run-note
files_touched = [
  "tomlctl/src/plan/milestone.rs",
  "tomlctl/src/plan/gate/record.rs",
  "tomlctl/src/plan/probes.rs",
  "tomlctl/tests/plan_milestone.rs",
  "claude/skills/tomlctl/references/plan-milestone.md",
  "claude/skills/tomlctl/references/plan-probes.md",
]

[[provides]]
symbol = "plan::milestone::check_milestone_id"
path = "tomlctl/src/plan/milestone.rs"
use = "refuse a milestone id the Workflow scripts cannot run; STORED_ID_REMEDY is the advice for an id already stored"
changed = "add, gate record and the probe script now refuse the same ids, so `.` and `_` are refused by all three"
owns = "which characters a milestone id may hold"

[[reuse]]
need = "the rule for a milestone id"
found = "tomlctl/src/plan/milestone.rs add, gate/record.rs check_file_safe, probes.rs gate_row_key"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 90"
result = "pass"
```

## What changed

- `milestone.rs`: `check_milestone_id` and `STORED_ID_REMEDY`; `add` calls the check after trimming.
- `gate/record.rs`: `check_file_safe` is gone; the shared check runs in its place.
- `probes.rs`: `gate_row_key` uses the shared check.
- `plan_milestone.rs`: `an_id_the_workflows_cannot_run_is_refused`.
- `plan-milestone.md`: the `--id` row says what is refused.
- `plan-probes.md`: the gate-probes id rule matches. Request Q6, item p1 granted.

Messages that read differently, all now opening "milestone id `<id>` is refused: an id is an ASCII letter or digit followed by ASCII letters, digits and `-`":

- `plan milestone add` with a blank id (it read "`--id` must not be empty").
- `plan run gate` with a stored id outside the rule (it read "cannot name a gate log file"), now ending with the drop-and-add advice.
- `plan probes --emit --gates` for such an id (it read "to key a probe row"), with the same advice.

`plan milestone update` and `drop` do not call the check.
