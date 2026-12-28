Status: done — the repository itself is refused as a base path, and the run report strips wrappers with the audit's own function

```toml run-note
files_touched = [
  "tomlctl/src/agents/audit.rs",
  "tomlctl/src/plan/milestone.rs",
  "tomlctl/src/plan/run_report.rs",
  "tomlctl/tests/plan_milestone.rs",
  "tomlctl/tests/plan_run_records.rs",
]

[[deviations]]
what = "run_report.rs tests only `escapes(&path).is_some()`, without the `path.is_empty() ||` the finding's fix words"
why = "`claims::escapes` already gives no reason for an empty path, so the extra test would do nothing; the kept test covers the empty path"
means = "the finding's worded replacement for is_repo_relative"

[[provides]]
symbol = "agents::audit::without_wrappers"
path = "tomlctl/src/agents/audit.rs"
use = "a command less its leading time, timeout, nice, env and VAR=value words"
changed = "an assignment whose quotes open and close in its one word, such as RUSTFLAGS=\"-Dwarnings\", is now stripped too"

[[provides]]
symbol = "plan::milestone::check_repo_path"
path = "tomlctl/src/plan/milestone.rs"
use = "refuse a path that is empty, absolute, climbs out of the repository or names the repository itself"
changed = "`.` and `./` are refused, for --gate-lock and a surface's paths, direction and patch as well as the base flags, and the message ends with the reason"

[[reuse]]
need = "whether a path can name a file of the repository"
found = "tomlctl/src/plan/claims.rs escapes"
did = "called"

[[reuse]]
need = "whether a path names the repository itself"
found = "tomlctl/src/generated.rs canonical_path"
did = "called"

[[reuse]]
need = "strip the wrappers a command runs under"
found = "tomlctl/src/agents/audit.rs without_wrappers"
did = "extended"

[[reuse]]
need = "read a backslash inside double quotes"
found = "tomlctl/src/gate/runner/mod.rs quoted_backslash"
did = "called"

[[reuse]]
need = "whether every quote a word opens is closed in it"
found = ""
did = "new"

[[tangential]]
kind = "debt"
area = "claude/skills/tomlctl/references/plan-milestone.md"
summary = "the --base-link row lists the refused paths as absolute, with a `..` part or given twice, and does not say that `.` and `./` are refused; --base-overlay points at the same rule"
why = "the flag table is where an author looks up which base paths are taken"
proposal = "add `.` to the refused paths in the --base-link row"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 91"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/plan::run_report::tests/) | test(/agents::audit::tests/) | test(/^plan_surface::/) | test(/^plan_run_records::report/) | test(/^plan_milestone::(base_|gate_meta)/)'"
result = "pass"
```

## What changed

- `agents/audit.rs`: `is_assignment` takes a value whose quotes all close within the word, read by the new
  private `quotes_close`. A value with a space inside its quotes still ends the stripping. `is_assignment`
  also serves the tree-copy search, which reads words with their quotes already removed, so only a value
  holding literal, paired quote characters reads differently there.
- `plan/run_report.rs`: `split_segments` calls `audit::without_wrappers`; `without_timeout`, `is_assignment`
  and `is_repo_relative` are gone. Accept checks, gates and worker checks go through the same function, so
  both sides of a comparison are stripped alike. A copy of the tree or a build outside it is still judged
  first, on the whole command, so a wrapper hides neither. A report row's `path` is now checked by
  `claims::escapes`: a first segment holding a colon that is no drive letter, such as `ab:c/x`, was refused
  and is now taken. The path test keeps its cases and reads them through `parse_rows`.
- `plan/milestone.rs`: `check_repo_path` is built on `claims::escapes` and `generated::canonical_path`.
  Its other callers, `--gate-lock` and the surface paths, refuse `.` as well; neither can mean anything by it.
- `tests/plan_milestone.rs`: `.` and `./` are refused for each base flag by `add` and `update`.
- `tests/plan_run_records.rs`: an accept check under `timeout`, `time`, `nice`, `env` or a quoted assignment
  is allowed, and another build under `time` stays a breach. `report_flow` now calls
  `report_flow_accepting`, which takes the accept check.

The task's files already held uncommitted edits of earlier tasks when this one started; they were kept.
The narrow test run by hand passed 72 of 72.
