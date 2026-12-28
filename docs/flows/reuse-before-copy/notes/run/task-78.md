Status: done — one function gives a round's latest gate run and one a milestone's, and a task's own file is recognised however its entry is spelt

```toml run-note
files_touched = [
  "tomlctl/src/plan/emit.rs",
  "tomlctl/src/plan/gate/list.rs",
  "tomlctl/src/plan/gate/record.rs",
  "tomlctl/src/plan/gate/run_dir.rs",
  "tomlctl/src/plan/gate/verdict.rs",
  "tomlctl/src/plan/next.rs",
  "tomlctl/src/plan/task_check.rs",
  "tomlctl/tests/plan_emit.rs",
]

[[deviations]]
what = "blocks.rs is unchanged: its private `refusal` stays"
why = "it tags the `--blocks` argument on the error, and the finding keeps a refusal that takes an argument name; errors::refusal would drop it"
means = ""

[[deviations]]
what = "whitespace_round keeps its own query for the round's latest full run"
why = "a narrow run may be the round's latest, so latest_run would give another run there"
means = ""

[[deviations]]
what = "forward_check in list.rs now calls accept_of_source, which no finding names"
why = "it parsed the same `accept:<task>:<n>` source and made the same lookup by hand, in the lines the spec lookup had to change anyway"
means = ""

[[provides]]
symbol = "gate::list::latest_run"
path = "tomlctl/src/plan/gate/list.rs"
use = "the latest recorded gate run of a round, of either scope, with its index in the plan's gate_rounds"
changed = "returns the index beside the run"

[[provides]]
symbol = "gate::list::latest_gate"
path = "tomlctl/src/plan/gate/list.rs"
use = "the latest recorded gate run of a milestone, by round then seq, of either scope"
changed = ""

[[provides]]
symbol = "gate::list::milestone_config"
path = "tomlctl/src/plan/gate/list.rs"
use = "the gates config a milestone's gate list and task checks read"
changed = "an entry or grant spelt with `//` or `/./` now counts as holding the config, so it is read at HEAD"

[[reuse]]
need = "whether a files entry owns a path"
found = "tomlctl/src/plan/claims.rs owns"
did = "called"

[[reuse]]
need = "the latest gate run of a round, with its index"
found = "tomlctl/src/plan/gate/list.rs latest_run"
did = "extended"

[[reuse]]
need = "the latest gate run of a milestone"
found = ""
did = "new"

[[reuse]]
need = "find a row, its spec or its milestone"
found = "tomlctl/src/tasks/schema.rs Store::find, spec_for, milestone"
did = "called"

[[reuse]]
need = "start git cleared of a hook's variables"
found = "tomlctl/src/git_stdin.rs git_at, git_quiet"
did = "called"

[[reuse]]
need = "a one-line validation refusal"
found = "tomlctl/src/errors.rs refusal"
did = "called"

[[reuse]]
need = "check the keys and texts of a payload or an NDJSON row"
found = "tomlctl/src/plan/run_look.rs check_keys, text; tomlctl/src/items/ndjson.rs check_row_keys"
did = "called"

[[reuse]]
need = "a flow's store folder"
found = "tomlctl/src/plan/claims.rs FlowPaths"
did = "called"

[[tangential]]
kind = "debt"
area = "tomlctl/src/plan/gate"
summary = "the paths a milestone's rows name are gathered by the same query in milestone_files of record.rs and in whitespace_round of list.rs"
why = "one writes the digests a failing run stores and the other looks them up by path, so a change to only one stops the whitespace-only carry"
proposal = "move milestone_files to list.rs and call it from both"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 78"
result = "pass"
```

## What changed

- `gate/list.rs`: `latest_run` also gives the run's index, and `latest_gate` is new beside it.
  `milestone_config` asks `claims::owns`. Specs, rows and milestones come from the store's lookups, and git
  starts through `git_at`.
- `gate/record.rs`: its own `latest_run`, `check_keys` and `refusal` are gone, as are its hand-built git
  command and flow folder.
- `gate/verdict.rs`, `next.rs`, `emit.rs`: the milestone's latest run comes from `latest_gate`.
  `emit::spec_of` is deleted.
- `gate/run_dir.rs`: the private refusal is replaced by the shared one.
- `task_check.rs`: `among` asks `claims::owns`, so a failure in `src/a.rs` belongs to a task whose files hold
  `src//a.rs`.

New tests: `a_file_entry_with_a_doubled_slash_is_the_tasks_own`, a unit test of the noise rule in
`task_check.rs`, and `a_gates_config_entry_with_a_doubled_slash_is_held` in `tests/plan_emit.rs`.

## What a user could see

- The two fixes above.
- `plan run gate` names every unknown key of a row or an `--accept` payload at once, not only the first.
- Git calls in the gate code also ignore `GIT_COMMON_DIR` and `GIT_OBJECT_DIRECTORY` from a hook.

## Left as they were

In `record.rs`, a `skip` row's key check has wording of its own, and the `--accept` payload's `backlog` accepts
`null` and its `commands` must be present, which the shared readers do not do.

The task check's first call reported one test as noise, because another task's test file did not compile yet;
the second call passed all 15 checks. The full suite was not run; it is the gate's.
