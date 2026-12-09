Verdict: The Workflow script cannot read a file or take input mid-run, so the stop-starting request has to reach it through a worker's return (an optional `drain` field read at implement-v2-milestone.js:356-360); progress comes from the task store, not the script; and the exclusive `builds` slot (implement-v2-milestone.js:313-317) should go, replaced by a build cap.

```toml sources
read_at = "cad29023c8a9b96f822aac007d7d1fd84a8fbf44"
dirty = []

[[source]]
path = "claude/workflows/implement-v2-milestone.js"
line = 336
claim = "The pool loop fills slots only at start and right after a worker return (Promise.race, then the for-loop on the next turn)"

[[source]]
path = "claude/workflows/implement-v2-milestone.js"
line = 313
claim = "buildWaiting/canStart: a builds task starts only on an empty pool, and while one is ready nothing else starts"

[[source]]
path = "claude/workflows/implement-v2-milestone.js"
line = 306
claim = "compiles() recognises only .rs and Cargo.toml, so max_compile_parallel does nothing in a .NET or TS repo"

[[source]]
path = "claude/workflows/implement-v2-milestone.js"
line = 45
claim = "RETURN_SCHEMA is the only data channel from an agent to the script; additionalProperties false"

[[source]]
url = "https://code.claude.com/docs/en/workflows"
claim = "Workflow runtime: no mid-run user input, no direct filesystem or shell access from the script; body has agent/pipeline/parallel/phase/log/args only; p pauses and x stops from /workflows"

[[source]]
path = "tomlctl/src/plan/emit.rs"
line = 942
claim = "builds = some accept entry with effective owner worker and writes_build true"

[[source]]
path = "tomlctl/src/tasks/schema.rs"
line = 332
claim = "Effective owner: run_by, else gate when writes_build (the default), else worker"

[[source]]
path = "claude/skills/implement-v2-engine/references/drain.md"
line = 142
claim = "Drain-minted fix tasks carry run_by worker and writes_build true, so they are the rows that get builds"

[[source]]
path = "tomlctl/src/plan/task_check.rs"
line = 288
claim = "task-check runs gate-owned accept checks as kind test with build_lock set, on plan rows the pool runs in parallel"

[[source]]
path = "tomlctl/src/plan/task_check.rs"
line = 163
claim = "noise and not_run for lock or budget count as passed"

[[source]]
path = "tomlctl/src/gate/run_list.rs"
line = 856
claim = "build_lock: an OS file lock on .implement-v2-runs/build.lock held only for one command's run, polled up to lock_wait_s"

[[source]]
path = "tomlctl/src/cli/types/plan.rs"
line = 936
claim = "task-check --lock-wait-s defaults to 240 s, --budget-s to 570 s"

[[source]]
path = "claude/agents/plan-worker-lite.md"
line = 96
claim = "The worker's reproducer procedure assumes the pool gives it the build alone"

[[source]]
path = "claude/skills/implement-v2-engine/references/drain.md"
line = 40
claim = "Precedent for an index whose unstarted rows stay pending and are not relaunched (missing agent type)"

[[source]]
path = "glimpse/CLAUDE.md"
line = 3
claim = "glimpse already draws a flow's task DAG and running agents from tasks snapshot and agents.toml"
```

## Answer

1. **Drain.** No other Workflow API settles this. The runtime gives the script no filesystem or shell access and no mid-run input, and `/workflows` pause (`p`) and stop (`x`) are user keys: stop kills workers mid-edit, which is what the soak did, and pause leaves a run this script never resumes. The script learns things only from `agent()` returns. Every start after the first fill happens right after a worker returns (implement-v2-milestone.js:356-360, then the loop at :346). So the return is the right place to check, and checking there costs no extra agent.
   - The orchestrator writes a request file under the git-ignored `.implement-v2-runs/<slug>/`, best through a small tomlctl verb.
   - Each worker reads it as its last act, after its final status write, and returns an optional `drain: true`.
   - On the first `drain: true`, the script starts nothing more. Tasks in flight finish, unstarted rows stay `pending` and are reported as held (not `blocked`), and the index gets `drained: true`.
   - drain.md then relaunches nothing, the same way as the missing-agent case at drain.md:40. A worker that forgets the field only delays the stop by one return.
   - A probe agent before each start would also work, at one agent per start. Keep it as a fallback only.
2. **Progress.** The script cannot write a progress file. The live state of a milestone is already in the task store: workers move their rows `pending` → `in-progress` → final. Running agents are in `agents.toml` through the glimpse hook, and the request file shows whether a drain was asked for. Publish progress as a read verb, a small launch record the orchestrator writes at launch, and the shape the runner-resilience lens defines. Keep the script out of it.
3. **`writes_build` slot.** Drop the exclusive slot. Today it reaches almost only drain-minted fix rows. Plan rows' building checks already run in parallel under task-check's build lock. The rule also stops the whole pool from refilling while a `builds` task waits. It needs three changes with it:
   - Count `builds` tasks, and building files beyond `.rs`, against a build cap, so waits on the lock stay under its 240 s.
   - Update the worker's reproducer step so a `noise` or `not_run` result means "inconclusive", not "does not reproduce".
   - Settle the cap's default.

   needs-plan.

## Findings

- **Library/API or file**: Claude Code Workflow runtime (docs at code.claude.com/docs/en/workflows, fetched 2026-12-09 via Context7 `/websites/code_claude`); claude/workflows/implement-v2-milestone.js:45 `RETURN_SCHEMA`
- **Source**: Context7 query "Workflow script hooks... filesystem access" → table "Behavior and limits": "No mid-run user input" and "No direct filesystem or shell access from the workflow itself"; the workflow-authoring reference repeats "No filesystem or Node.js API access"
- **Evidence-grade**: high
- **Finding**: The script cannot read a drain-request file, and nothing lets a caller message a running run. The only way in is an agent's return, so the request must ride the worker's return object.
- **Details**: The script globals are `agent`, `parallel`, `pipeline`, `workflow`, `phase`, `log`, `args` and `budget`. The script has no fs or require, and `import()` fails. `p` (pause or resume) and `x` (stop) in `/workflows` are user UI and cannot be reached by the orchestrator. Stopping restarts agents that were still running. This script never resumes (the comment at implement-v2-milestone.js:10).
- **Counter**: A Workflow API that lets a script read a file or receive a message mid-run, documented after 2026-12-09 or present in an undocumented Claude Code build, would make a direct file read possible.
- **Impact on plan / report**: Design the drain as a return field plus a request file. Do not plan any script-side I/O.

- **Library/API or file**: claude/workflows/implement-v2-milestone.js:336-361 (pool loop), :217 `missingAgent` precedent
- **Source**: file read; the loop fills slots at :346-350, then waits on `Promise.race` at :356 and records with `toEntry` at :359
- **Evidence-grade**: high
- **Finding**: Every start after the first fill happens right after a worker return. A `drain` flag that `toEntry` reads gives the exact moment to stop starting, at no extra agent cost. The stop path should copy `missingAgent`: start nothing, let in-flight tasks drain, keep the rest `pending`.
- **Details**:
  - Add an optional `drain: {type: 'boolean'}` to `RETURN_SCHEMA`. Keep it optional so an older worker still validates.
  - Add a `drainRequested` latch that `toEntry` sets.
  - Have the loop at :337 take the latch the way it takes `missingAgent`, but report unstarted tasks with a new status such as `held`, so drain.md does not read them as `blocked`.
  - Put `drained` in `index()`.
  - plan-worker-lite.md and plan-worker-deep.md gain a last step: read the request with a tomlctl read verb, after the status write at step 10, and set the field.
  - drain.md gains a rule like the one at drain.md:40: relaunch nothing, and report that the milestone was held at the user's request.
  - reentry.md resumes with `/implement-v2 <slug>` after the request file is cleared.
- **Counter**: A worker that skips the read never stops the pool, so the drain lands one return late or never. If tests show workers skip it, the fallback is one low-effort probe agent per start.
- **Instances**: implement-v2-milestone.js (schema, toEntry, loop, index); claude/agents/plan-worker-lite.md, plan-worker-deep.md (return block and the final step); claude/skills/implement-v2-engine/references/drain.md, reentry.md; a tomlctl verb pair to write and read the request (with its row in claude/skills/tomlctl/references/plan.md and a case in tomlctl/tests/output_options.rs)
- **Impact on plan / report**: One milestone task per side (script, workers, engine refs, tomlctl verb). needs-plan, because the tomlctl verb must land before the worker text that calls it.

- **Library/API or file**: glimpse/CLAUDE.md:3; implement-v2-milestone.js:62 `log()`
- **Source**: file read; glimpse draws "a flow's task DAG, checkpoints and running agents from a `tasks snapshot`"; `log()` reaches only the `/workflows` narrator
- **Evidence-grade**: medium (inferred from glimpse docs; I did not run glimpse against a live run)
- **Finding**: Milestone progress should come from the stores the run already writes, plus a launch record and the request file, not from the script.
- **Details**: The task store carries each row's live status, written by its worker at plan-worker-lite.md steps 6 and 10. `agents.toml` carries running agents. The pool's own facts can be computed from the store, or the orchestrator can write them once at launch: blocked means pending behind a non-`done` need, held means pending after a drain. Use the same feed shape the runner-resilience lens sets for the gate.
- **Counter**: A consumer that needs a sub-task progress tick (inside one worker) cannot get it from the store. Only the worker could write that, which goes against the single-writer rule at plan-worker-lite.md:196.
- **Impact on plan / report**: The progress feed for a milestone is a tomlctl read over existing records. The script needs no change for progress.

- **Library/API or file**: implement-v2-milestone.js:309-317 (`builds`, `buildWaiting`, `canStart`); tomlctl/src/plan/emit.rs:942-946; tomlctl/src/tasks/schema.rs:332-340; claude/skills/implement-v2-engine/references/drain.md:142
- **Source**: file read
- **Evidence-grade**: high
- **Finding**: The exclusive slot covers only rows whose effective owner is `worker` and whose `writes_build` is set. By default that is only drain-minted fix tasks, which explains B-bb078967's "uneven marking". Plan rows that build go through task-check's lock in parallel already. And `buildWaiting()` stops every start until the pool empties. Drop the slot.
- **Details**:
  - `writes_build` absent means true, so the owner is `gate` and `builds` is false. Only `run_by = "worker"` with `writes_build = true` sets `builds`, which drain.md:142 mints on every fix task.
  - task_check.rs:288-290 runs gate-owned checks as kind `test` with `build_lock` set, and the pool runs those rows side by side.
  - The lock at run_list.rs:856-893 already serialises the building command. The slot adds only "no sibling is mid-edit while my build runs", and task_check.rs:402 `is_noise` already handles that by classifying a failure outside the task's files as noise.
- **Counter**: If the reproducer's first run (before the edit, plan-worker-lite.md:96) must see a tree no sibling is changing, the slot earns its cost. But `is_noise` turns a sibling's break into a pass, so that run would read "does not reproduce". Fix the worker text instead.
- **Instances**: implement-v2-milestone.js `canStart`/`buildWaiting`/`buildingInFlight` and header comment :18-20; claude/agents/plan-worker-lite.md:96, plan-worker-deep.md:96; claude/skills/implement-v2-engine/references/run-milestone.md:190, :286
- **Impact on plan / report**: Replace the slot with a cap (next record) and change the reproducer step to treat `noise` or `not_run` as "inconclusive, run again after siblings return". needs-plan.

- **Library/API or file**: tomlctl/src/cli/types/plan.rs:936-948 (`lock_wait_s` 240, `budget_s` 570); tomlctl/src/plan/task_check.rs:163-165; implement-v2-milestone.js:306 `compiles`
- **Source**: file read
- **Evidence-grade**: high
- **Finding**: Without the slot, unbounded building tasks queue on one lock. A check that waits more than 240 s is `not_run` for reason `lock`, which task-check counts as passed. The proof is then silently left to the gate. The only cap, `max_compile_parallel`, recognises nothing but `.rs` and `Cargo.toml`.
- **Details**:
  - In the soak's .NET repo a building task took about 4.5 min, so a third queued task would pass 240 s.
  - Count `builds` tasks against `COMPILE_CAP` too, and default that cap to 1 or 2 when `builds` rows are present.
  - Let `compiles()` take the build-input globs from `.claude/gates.toml` rather than a hard-coded Rust regex.
- **Counter**: If the measured lock hold per check is well under 240 s / (cap−1), no cap is needed. A timing of `task-check` under parallel `builds` rows in a .NET repo would settle this.
- **Impact on plan / report**: Pick the cap default and the source for `compiles` as part of the same milestone as dropping the slot.

Coverage: read in full implement-v2-milestone.js; read in part task_check.rs (30-430), run_list.rs (lock, stop), emit.rs (launch builds), schema.rs owner, plan-worker-lite.md, drain.md, run-milestone.md, brief.md, glimpse/CLAUDE.md, backlog B-45b0f95b and B-bb078967 (evidence dirs absent locally). Ruled out: a probe agent per start (one agent per launch, kept only as a fallback); stop or pause from `/workflows` (kills mid-edit, or is user-only); script-written progress file (no fs API). Side note for a sibling lens: the gate runner's `stop::install` does nothing on Windows (run_list.rs:1134), so a stop cannot end a gate command there. "Drain" already names the post-run step (drain.md), so call the request "hold" or "stop starting" to avoid confusion.
Searched: Context7 `/websites/code_claude` queries "Workflow script hooks ... filesystem access", "workflows pause a run", "workflow run paused state" (2026-12-09); the workflow-authoring skill reference; ToolSearch "workflow stop send message running" (no tool). Newest source: code.claude.com/docs/en/workflows as served 2026-12-09 (mentions v2.1.318). Dead end: what `p` pause does to agents already running is not documented.
