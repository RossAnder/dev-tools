Status: done — the gate record pages now say what the record does on outcomes, base reruns, skip marks and acceptances

```toml run-note
files_touched = ["claude/skills/tomlctl/references/plan-run.md", "claude/skills/tomlctl/references/plan-store.md", "claude/skills/implement-engine/references/gate.md"]

[[provides]]
symbol = "Run directories, the base = \"skip\" bullet"
path = "claude/skills/tomlctl/references/plan-run.md"
use = "the one rule for when a failed command is marked base = \"skip\""
changed = "states both conditions; plan-store.md and gate.md link to it"

[[reuse]]
need = "when a failed command is marked base = \"skip\""
found = "claude/skills/tomlctl/references/plan-run.md, Run directories"
did = "extended"

[[reuse]]
need = "how a base rerun's result sets the base keys"
found = "claude/skills/tomlctl/references/plan-run.md, Base reruns"
did = "extended"

[[reuse]]
need = "which command a base acceptance may name"
found = "claude/skills/tomlctl/references/plan-run.md, Gate acceptances"
did = "extended"

[[reuse]]
need = "what a look's why records"
found = "claude/skills/implement-engine/references/finished-look.md, Record the answer"
did = "called"

[[tangential]]
kind = "debt"
area = "claude/skills/tomlctl/references/plan-run.md"
summary = "Gate acceptances says an accept or extra-round names a command of the run, but check_accept in tomlctl/src/plan/gate/record.rs also takes the full command a narrow entry stands for, whatever the kind"
why = "the page states a narrower rule than the verb for two of the three kinds"
proposal = "move the sentence on naming a command either way up to the line that introduces both bullets"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 174"
result = "pass"
```

## What changed

Each statement was checked against `mark`, `target_paths`, `apply_base`, `record_base` and `check_accept` in
`tomlctl/src/plan/gate/record.rs`, and `round_outcome` in `verdict.rs`.

- `plan-run.md`:
  - The `base = "skip"` bullet gives both conditions, and limits the no-path sentence to a command that names
    no target path or one that exists at `HEAD`.
  - The Base reruns table splits a failure with no ids in two, and the printed shape documents `base_summary`.
  - A `base` acceptance may name the run's command or the full command its list entry narrows, and is stored
    as the full one.
  - The report section names `plan view --for digest`.
  - A look's `why` may be the picked option's label.
- `plan-store.md`:
  - The round `outcome` row agrees with `plan-run.md`, and the look's `why` row matches too.
  - The `base` row links to the skip rule.
  - The `base_checked` row said it is true once the tests were rerun, which contradicted the split table, so it
    now links to that table. No finding listed this row, but it states the same rule.
- `gate.md`: step 7 names the skip mark and links to the rule.
