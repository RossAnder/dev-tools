Status: done — the run verbs call the shared lookups, step names, store loader, folder names and git starter; the task check still exits 1 on the one accept check whose granted correction is not stored yet

```toml run-note
files_touched = [
  "tomlctl/src/plan/checkpoint.rs",
  "tomlctl/src/plan/drift.rs",
  "tomlctl/src/plan/duplicates.rs",
  "tomlctl/src/plan/emit.rs",
  "tomlctl/src/plan/holders.rs",
  "tomlctl/src/plan/lane.rs",
  "tomlctl/src/plan/next.rs",
  "tomlctl/src/plan/probes.rs",
  "tomlctl/src/plan/progress.rs",
  "tomlctl/src/plan/run_notes.rs",
  "tomlctl/src/plan/schedule.rs",
  "tomlctl/src/plan/task_check.rs",
  "tomlctl/src/plan/worktree.rs",
]

[[deviations]]
what = "Store::milestone and Store::spec_for also replace inline lookups in probes.rs, duplicates.rs and drift.rs, which the findings do not list for them"
why = "They are the same lookup in files this task holds, and the results are the same because ids and refs are unique"
means = ""

[[provides]]
symbol = "holders::holder"
path = "tomlctl/src/plan/holders.rs"
use = "which other row holds a requested path"
changed = "an unknown requester is refused as `not_found`, worded `no task <n> in the store`; it was `validation`, worded `in the task store`"

[[provides]]
symbol = "holders::run_dir"
path = "tomlctl/src/plan/holders.rs"
use = "the repo-relative folder of a flow's run files, under .implement-runs"
changed = ""

[[reuse]]
need = "find a task row, its spec or its milestone"
found = "tomlctl/src/tasks/schema.rs Store::find, spec_for, milestone"
did = "called"

[[reuse]]
need = "the step names of a run"
found = "tomlctl/src/plan/stage.rs prefixes, checkpoint::implement_step, store::REVIEW_STEP"
did = "called"

[[reuse]]
need = "load the task store for a plan verb"
found = "tomlctl/src/plan/store.rs load_tasks"
did = "called"

[[reuse]]
need = "start git and report its failure"
found = "tomlctl/src/git_stdin.rs git_at, git_stdout, git_output, git_quiet, git_failed, git_not_started"
did = "called"

[[reuse]]
need = "a flow's folders"
found = "layout::flow_dir, layout::FLOWS_DIR, layout::DOCS_FLOWS_DIR, claims::FlowPaths, holders::run_dir"
did = "called"

[[reuse]]
need = "the premise words, sidecar suffix, one-line refusal, unknown-task refusal and slashed path"
found = "tasks::schema, integrity::SIDECAR_SUFFIX, errors::refusal, tasks::schema::unknown_task, io::slashed_display"
did = "called"

[[tangential]]
kind = "debt"
area = "tomlctl/src/plan/lane.rs"
summary = "lane_check in lane.rs and latest_run in run_notes.rs both find the latest unskipped implement run and refuse a missing one or one without task ids, in the same words"
why = "a change to either rule or message reaches only one of the two verbs"
proposal = "return the run from one function and call it from both"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 77"
result = "fail"

[[checks]]
command = "! git grep --untracked -qE 'const [A-Z_]+: &str = \"(implement|reproduce|visual|before|elaborate):\"' -- tomlctl/src/plan ':!tomlctl/src/plan/stage.rs' ':!tomlctl/src/plan/request.rs' ':!tomlctl/src/plan/run_report.rs'"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(an_unknown_requester_is_refused)'"
result = "pass"
```

## The one check that still fails

The task check passes 16 of its 17 checks. The other is the first accept check, which searched all of
`tomlctl/src/plan` for private step-name constants. The two left are in `request.rs` and `run_report.rs`,
which task 94 holds and has yet to move.

Request Q6 asked to leave those two files out of this row's check. The orchestrator granted it, and puts the
whole-tree form on task 94 at the drain. The stored check is unchanged until then, so the task check still
exits 1. The amended check, run by hand, passes.

## What changed

- `emit.rs`, `probes.rs`, `task_check.rs`, `checkpoint.rs`, `next.rs`, `duplicates.rs`, `schedule.rs`: the
  store is loaded by `store::load_tasks`. `emit::spec_of` stays for its callers under `gate/`.
- `lane.rs`, `run_notes.rs`, `progress.rs`, `checkpoint.rs`, `next.rs`: step names come from `stage.rs`, and
  an implement step is built by `implement_step`. `lane::run_store_digest` keeps its own load, since it reads
  leniently on purpose.
- `drift.rs`, `worktree.rs`, `emit.rs`, `checkpoint.rs`, `task_check.rs`: git starts through `git_at`, so a
  variable a hook exports no longer names another repository.
- `progress.rs`: `refresh_for_store` compares the store's folder with `layout::flow_dir`.
- `holders.rs`: the unknown-requester test now also checks the error kind.

## What a user could see

- The new kind and wording of the unknown-requester refusal, above.
- When git cannot be started at all, `plan drift` names the log range in its message, and `plan checkpoint`'s
  error no longer carries the repository root as its file.

The full suite was not run; it is the gate's.
