Status: done — `plan task-check` runs the command of a granted correction in place of the stored one, and leaves an entry corrected without a command to the gate

```toml run-note
files_touched = [
  "tomlctl/src/plan/schema_request.rs",
  "tomlctl/src/plan/schema.rs",
  "tomlctl/src/plan/request.rs",
  "tomlctl/src/plan/task_check.rs",
  "tomlctl/src/cli/types/plan.rs",
  "tomlctl/tests/plan_request.rs",
  "tomlctl/tests/plan_task_check.rs",
  "claude/skills/tomlctl/references/plan-request.md",
  "claude/skills/tomlctl/references/plan-task-check.md",
  "claude/skills/tomlctl/references/plan-store.md",
]

[[deviations]]
what = "`plan request add` also refuses a `check` for an accept entry judged on captures (`run_by = \"look\"`)"
why = "Such an entry must keep an empty command, so the drain could never write the correction, and nothing would run it"
means = "the spec's list of refusals"

[[provides]]
symbol = "ChangeItem::accept"
path = "tomlctl/src/plan/schema_request.rs"
use = "the position from 0 of the accept entry a change item corrects, with the corrected command in `check`"
changed = "a plan store holding either is stamped schema version 15, which older binaries refuse"

[[provides]]
symbol = "ACCEPT_ENTRY_SCHEMA_VERSION"
path = "tomlctl/src/plan/schema.rs"
use = "the newest plan store stamp; the next added shape goes above it in write_version"
changed = ""

[[provides]]
symbol = "Naming an accept entry"
path = "claude/skills/tomlctl/references/plan-request.md"
use = "the rule on a change item's `accept` and `check` keys, to link to from other pages"
changed = ""

[[reuse]]
need = "find the unapplied grants of one task"
found = "tomlctl/src/plan/lane.rs granted_paths"
did = "followed"

[[reuse]]
need = "leave a check to the gate and record it as deferred"
found = "tomlctl/src/plan/task_check.rs defers, and the deferred branch of run"
did = "extended"

[[reuse]]
need = "read a non-empty string and check the keys of a payload item"
found = "tomlctl/src/plan/run_look.rs text, check_keys"
did = "called"

[[reuse]]
need = "read a non-negative integer from a stored record"
found = "tomlctl/src/plan/schema.rs required_u32"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 4"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^plan_task_check::/) + test(/^plan_request::/) + test(/plan::(task_check|request|schema_request)::tests/)'"
result = "pass"
```

## What changed

- `schema_request.rs`, `schema.rs`: a change item holds an optional `accept` position and `check`
  command, each written only when given. A store holding either is stamped 15; any other keeps the
  stamp it had.
- `request.rs`: `add` takes the two keys. It refuses, posting nothing, either key on another field,
  `check` without `accept`, a position the spec does not hold, and one entry named by two items.
  `list` prints each key only where the item gave it, so a request without them is listed as before.
- `task_check.rs`: before the gate sets and the checks are read, each granted, unapplied command
  replaces the stored one on the loaded task store, never on disk. `defers` became `deferral`, which
  gives the reason a check is left to the gate: its declared duration, or a grant with no command,
  whose summary names the request. `--list` marks both. Should two unapplied requests name one entry,
  the later wins.
- `cli/types/plan.rs`: the payload shown in `add --help` names the two keys.
- The three reference pages describe the keys, the refusals, the stamp and what the task check does.
- Tests cover a worker-owned and a gate-owned entry in each case, and that a result recorded before
  the drain is credited by the gate list once the correction is in the spec.

A correction given as a command is run on the worker's machine once the orchestrator grants it, as any
accept check is. An open, denied or needs-user item never reaches the shell, which a test holds.

The first task check met a compile error in a neighbouring task's file, reported as noise. The second,
after that file settled, passed all 14 checks. The narrow run by hand passed 77 tests.
