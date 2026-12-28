Status: done — all six findings fixed, with tests, and the audit's copies of two rules removed

```toml run-note
files_touched = [
  "tomlctl/src/agents/audit.rs",
  "tomlctl/src/agents/guard.rs",
  "tomlctl/src/gate/runner/mod.rs",
  "tomlctl/src/plan/run_report.rs",
  "tomlctl/src/plan/claims.rs",
  "tomlctl/src/gates_config.rs",
  "tomlctl/src/plan/gate/list.rs",
  "tomlctl/src/plan/checkpoint.rs",
  "tomlctl/src/plan/emit.rs",
  "tomlctl/src/cli/types/plan.rs",
  "tomlctl/tests/plan_run_records.rs",
  "tomlctl/tests/plan_emit.rs",
  "tomlctl/tests/agents_audit.rs",
  "claude/skills/tomlctl/references/agents.md",
  "claude/skills/tomlctl/references/plan-engine.md",
  "claude/skills/tomlctl/references/plan-store.md",
  "claude/skills/implement-engine/references/apply-rows.md",
]

[[deviations]]
what = "The audit calls the runner's `is_assignment` instead of a new `names_variable` of its own, and `is_assignment` plus `quotes_close` in audit.rs became one `after_shell_word`."
why = "The runner already held exactly the name-only test, so a split would have left two copies. One scan answers both whether the quotes close and where the word ends; keeping `quotes_close` would have needed a second scan for the end."
means = "F527's and F533's fix: split `is_assignment` in audit.rs into `names_variable` and `is_assignment`"

[[deviations]]
what = "`audit::load_config` is removed; its callers use `gates_config::load_or_refusal`, and two unit tests use `load`."
why = "Once it only forwarded to the new function it was a second name for it."
means = "F537's fix: call `load_or_refusal` from `load_config`"

[[deviations]]
what = "`load_at_head` also names the file when it falls back to an ignored working-tree config."
why = "The finding says it already names the file, but that branch passed on the bare reason of `load`, the same failure by another route."
means = "F537's fix, which leaves `load_at_head` as it is"

[[provides]]
symbol = "gates_config::load_or_refusal"
path = "tomlctl/src/gates_config.rs"
use = "load the working tree's gates config for a verb that cannot go on without it"
changed = "`plan emit gate-list`, `agents audit` and `plan run report --include audit` now open the refusal with `.claude/gates.toml: `, for a read, TOML or key error"

[[provides]]
symbol = "gates_config::load_at_head"
path = "tomlctl/src/gates_config.rs"
use = "load the gates config as committed at HEAD"
changed = "an error in an ignored working-tree config now names the file"

[[provides]]
symbol = "runner::is_assignment"
path = "tomlctl/src/gate/runner/mod.rs"
use = "whether the text before a word's first `=` is a shell variable name"
changed = ""

[[provides]]
symbol = "audit::without_wrappers"
path = "tomlctl/src/agents/audit.rs"
use = "strip the wrappers and assignments before a command"
changed = "an assignment whose quoted value holds a space is dropped too; only a quote that never closes ends the stripping"

[[provides]]
symbol = "claims::escapes"
path = "tomlctl/src/plan/claims.rs"
use = "why a path can name no file of the repository"
changed = "a path such as `https://x/y` or `file:///x` now gives `is a URL`, so every caller refuses it: owners, requests, milestone paths, survey folders, design paths, critique pairs and surface names"

[[provides]]
symbol = "checkpoint::last_ok_reproduce"
path = "tomlctl/src/plan/checkpoint.rs"
use = "when a milestone's latest reproduce check that finished `ok` started"
changed = ""

[[reuse]]
need = "whether a lexed word is a shell assignment"
found = "tomlctl/src/gate/runner/mod.rs is_assignment"
did = "extended"

[[reuse]]
need = "find where a raw shell word ends and whether its quotes close"
found = "tomlctl/src/agents/audit.rs quotes_close"
did = "extended"

[[reuse]]
need = "refuse a config by name"
found = "tomlctl/src/ui_capture.rs command_or_refusal"
did = "followed"

[[reuse]]
need = "the latest reproduce run that finished ok"
found = "tomlctl/src/plan/checkpoint.rs last_reproduce"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 124"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast -E 'test(/^agents::(audit|guard)::/) or test(/^plan::(claims|run_report|checkpoint|next)::/) or test(/^gates_config::/) or test(/^gate::runner::tests::/) or test(/^agents_audit::/) or test(a_wrapped_accept_check_is_no_breach) or test(gate_list_names_a_gates_config) or test(reproduce_units_since_launch_filters)'"
result = "pass"
```

## What changed

- **Assignments before a command (F527, F533, F536).** `is_lead` and `named_paths` read words whose quotes are already gone, so they now test the name only, and `MSG="it's" cp -r .` and `A="it's" rg x .claude` are denied. `without_wrappers` reads raw text and drops an assignment up to the end of its quoted value. The clause in `agents.md` is removed.
- **URLs as paths (F534).** `claims::escapes` refuses a first segment ending in `:` with more after it. A drive letter still reads `is absolute`, and `ab:c/x` is still accepted.
- **Unreadable gates config (F537).** The gate list and the audit name the file. `plan check` keeps `load`.
- **Reproduce cut-off (F555).** `dispatched_files` cuts off at the latest reproduce run that finished `ok`. `last_reproduce`, which `plan next` reads, is unchanged and shares the run match. The flag's help and three reference pages say `finished ok`.

## Security

The guard change only widens what counts as a leading word, so it denies more and never less. The wider stripping in `without_wrappers` can turn a reported command into an allowed one, but only when what follows the assignment is itself an allowed run. Its scan does not follow quotes nested in `"$(...)"`: such a value leaves a remnant in front of the command, which then matches no allowed run in the forms considered; no test covers this.

## Request

Q11, `tomlctl/src/gate/runner/mod.rs`: granted. The edit widens the visibility of `is_assignment` and adds its doc line.

The 117 tests run by hand all passed. The accept check on reproduction is the gate's to run.
