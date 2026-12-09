Status: done — an end-to-end test drives a flow in local and in tracked mode and asserts git status stays clean of what each mode hides

```toml run-note
files_touched = ["tomlctl/tests/flow_tracking_e2e.rs", "tomlctl/tests/it.rs"]

[[deviations]]
what = "Two tests, each with its own fresh repository (one set to local, one to tracked), instead of one repository switched from local to tracked"
why = "A repo switched from local to tracked would hold files the local run left, and tracked mode's approve then needs them committed. Separate repos keep each mode's verdict independent, and the two tests run in parallel."
means = "action: a temp git repo set first to local and then to tracked mode"

[[deviations]]
what = "The fixture comes from common::sandbox plus a Repo helper in the new file. Each verb is spawned as the built binary from the repo root, with a bounded wait"
why = "The relative --run-dir and --blocks paths resolve against the working directory, and the in-process command wrapper keeps the test process's directory. The bounded wait follows plan_task_check and gate_replay."
means = "detail: use the existing fixture helpers in tests/common"

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 50"
result = "pass"
```

## What changed

- `tomlctl/tests/flow_tracking_e2e.rs` (new): each test starts from a committed base repository. The base holds a `.claude/gates.toml` declaring `sh tools/ok.sh` with a `files` form, the tool itself and `src/a.rs`. The test then runs these verbs in order: `flow tracking --set <mode>`, `plan open`, a filled brief, `plan decide`, `plan milestone add` with gate `sh tools/ok.sh`, `tasks add-many`, `plan approve --review skipped-low-risk` (tracked mode commits the plan first), `tasks update` to in-progress, `plan task-check --shell <bash>`, `tasks update` to done, `plan emit gate-list --run-dir`, `gate run-list`, `plan run gate --blocks`, `plan progress`, `backlog add`, and `review run start --slug` against a minimal lens catalogue kept outside the repo.
  - Before reading the status, the test asserts the flow really wrote `.claude/.locks`, the milestone `progress.json`, the task-check and gate run directories, the backlog, the flow's review store and `.review-v2-runs`, so a clean status cannot pass vacuously.
  - It then reads `git status --porcelain --ignored=no --untracked-files=all`. In local mode nothing may appear under `.claude/`, `docs/flows/`, `.implement-v2-runs/` or `.review-v2-runs/`. In tracked mode nothing may appear under `.claude/.locks/` or `.implement-v2-runs/`.
  - In tracked mode the test also requires `.claude/backlog.toml` to appear as untracked. This shows the status really lists untracked files one by one.
  - Payloads stay outside the repository and the captured stdout and stderr files are kept in a per-test temp directory, so neither shows up in the status.
  - Both tests skip when git or bash is missing, as the neighbouring tests do.
- `tomlctl/tests/it.rs`: added `mod flow_tracking_e2e;`. Another worker's in-flight `mod plan_progress;` line was already there, and I left it alone.

The task check ran both tests, and both passed in about 10 s each. Its log has one compiler warning, an unused `std::io::Write` in `tomlctl/src/tasks/list.rs`. My task does not hold that file, so another worker's edit is the likely source.
