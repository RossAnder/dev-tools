Status: done — stage.rs holds the step prefixes, plan/store.rs loads the task store, and the rounds and the page take the run folder from `holders::run_dir`

```toml run-note
files_touched = [
    "tomlctl/src/plan/mod.rs",
    "tomlctl/src/plan/page.rs",
    "tomlctl/src/plan/stage.rs",
    "tomlctl/src/plan/store.rs",
    "tomlctl/src/plan/surface_round.rs",
]

[[provides]]
symbol = "stage::IMPLEMENT_PREFIX, REPRODUCE_PREFIX, VISUAL_PREFIX, BEFORE_PREFIX, ELABORATE_PREFIX"
path = "tomlctl/src/plan/stage.rs"
use = "the prefix of a run's step name, before the milestone id"
changed = ""

[[provides]]
symbol = "store::REVIEW_STEP"
path = "tomlctl/src/plan/store.rs"
use = "the step name of a plan review run"
changed = ""

[[provides]]
symbol = "store::load_tasks"
path = "tomlctl/src/plan/store.rs"
use = "read a flow's task store strictly for a plan verb, refusing a flow with no plan"
changed = ""

[[reuse]]
need = "a flow's folder under .implement-runs"
found = "tomlctl/src/plan/holders.rs run_dir"
did = "called"

[[reuse]]
need = "the folders of a flow's stores and documents"
found = "tomlctl/src/layout.rs flow_dir, flow_docs_dir"
did = "called"

[[reuse]]
need = "a milestone's record by id"
found = "tomlctl/src/tasks/schema.rs Store::milestone"
did = "called"

[[reuse]]
need = "load a flow's task store for a plan verb"
found = "tomlctl/src/plan/request.rs load_tasks"
did = "copied"
why = "the plan moves it in two steps: request.rs belongs to another task, which deletes its copy"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 76"
result = "pass"
```

## What changed

- `stage.rs`: four new step prefixes beside `CHECKPOINT_PREFIX`, and `ELABORATE_PREFIX` is now visible to the other plan modules.
- `store.rs`: `load_tasks` stands here with the body of request.rs's copy, `REVIEW_STEP` is visible to the other plan modules, and `resolve` and `authored_dir` take their folders from `layout.rs` after the same slug check.
- `mod.rs`: `running_milestone` strips `stage::IMPLEMENT_PREFIX`.
- `page.rs`: finds the milestone with `Store::milestone` and names its page's folder with `run_dir`. An earlier task's uncommitted import change in this file was kept.
- `surface_round.rs`: `within` starts from `run_dir`.

No verb prints anything different.

`load_tasks`, `REPRODUCE_PREFIX`, `VISUAL_PREFIX` and `BEFORE_PREFIX` have no caller until task 77 moves the run verbs. They carry no `#[allow(dead_code)]`, because neither task 77 nor task 94 holds these files to remove one. The compiler may therefore warn that they are unused until then; the clippy gate does not refuse warnings.

`plan stage` keeps its own load of the task store: it follows the caller's `--strict-read`, where `load_tasks` always reads strictly, so moving it would change what a flow with no task store gets.
