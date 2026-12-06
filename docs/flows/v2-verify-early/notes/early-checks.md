Verdict: Only the worker prose blocks it: the `builds` slot already serves any row with a `run_by = "worker"`, `writes_build = true` accept (tomlctl/src/plan/emit.rs:752), but it holds the whole pool for that worker's entire run (claude/workflows/implement-v2-milestone.js:317). A tomlctl verb holding a repo lock only while a check runs, plus per-file format and lint forms printed in the worker view, would let workers catch their own slips for seconds of lock time.

```toml sources
read_at = "923b8f4ae4f2becf50f0bdd93e4df83dbd17ed36"
dirty = []

[[source]]
path = ".implement-v2-runs/postmortem-2026-12/01-gates.md"
line = 58
claim = "Every round 0 gate failed, on a format or lint slip (A, C) or on tests the worker recorded not-run (D, E, F); fix rounds took 5 to 11 min each"

[[source]]
path = ".implement-v2-runs/postmortem-2026-12/01-gates.md"
line = 340
claim = "Option F: the three variants (parallel-safe runners, the exclusive builds slot, a pre-gate accept sweep)"

[[source]]
path = ".implement-v2-runs/postmortem-2026-12/01-gates.md"
line = 457
claim = "Per-file format and lint forms reach a worker only when the project CLAUDE.md names them; A and C each lost a round"

[[source]]
path = ".implement-v2-runs/postmortem-2026-12/01-gates.md"
line = 113
claim = "Warm narrow nextest 1 to 3 s, warm full suite 5 s, 37 to 40 s when it has to build"

[[source]]
path = ".implement-v2-runs/postmortem-2026-12/07-workers-review.md"
line = 209
claim = "43 of 84 dispatches ran narrow tests anyway (102 bun, 24 nextest); the obedient workers' tests failed at the gate"

[[source]]
path = ".implement-v2-runs/postmortem-2026-12/07-workers-review.md"
line = 51
claim = "379 worker-minutes over 84 dispatches, about 4.5 min a worker; achieved pool concurrency 1.2x"

[[source]]
path = "claude/agents/plan-worker-deep.md"
line = 84
claim = "Worker never runs a Run by: gate check; per-file format check only when the project CLAUDE.md names one"

[[source]]
path = "claude/agents/plan-worker-deep.md"
line = 86
claim = "A building worker-owned check is said to belong only to a fix or diagnose row, run while the pool is otherwise empty"

[[source]]
path = "claude/agents/plan-worker-lite.md"
line = 84
claim = "Same check rules as the deep worker, lines 84 to 88"

[[source]]
path = "tomlctl/src/plan/emit.rs"
line = 752
claim = "launch-args marks any row builds when one accept entry is owner worker with writes_build, with no fix-row restriction"

[[source]]
path = "tomlctl/src/tasks/schema.rs"
line = 329
claim = "Effective owner: run_by, else gate when writes_build, else worker; owner_problem (343) does not refuse worker plus writes_build"

[[source]]
path = "tomlctl/src/tasks/schema.rs"
line = 2759
claim = "Unit test asserts a building worker-owned check has no owner problem"

[[source]]
path = "claude/skills/tomlctl/references/plan.md"
line = 577
claim = "Stale: says run_by worker on a check whose writes_build is not false is an accept-owner-invalid error"

[[source]]
path = "claude/skills/tomlctl/references/tasks-write.md"
line = 153
claim = "Stale: says worker on an entry whose writes_build is not false is refused"

[[source]]
path = "claude/skills/tomlctl/references/tasks-store.md"
line = 125
claim = "Correct: a worker-owned check may build; gate-list does not list it"

[[source]]
path = "claude/workflows/implement-v2-milestone.js"
line = 309
claim = "builds() / buildingInFlight() / buildWaiting() / canStart(): a builds row starts only on an empty pool, and while one is ready nothing else starts"

[[source]]
path = "claude/workflows/implement-v2-milestone.js"
line = 305
claim = "max_compile_parallel caps concurrent rows holding .rs or Cargo.toml, so workers' clippy checks already share the build lock"

[[source]]
path = "tomlctl/src/plan/view.rs"
line = 495
claim = "The worker view prints brief, decisions, contracts, task, findings, design and handovers, and no milestone gate or gate metadata"

[[source]]
path = "tomlctl/src/plan/view.rs"
line = 833
claim = "Per accept entry the view prints Check, Writes build and Run by"

[[source]]
path = "claude/skills/implement-v2-engine/references/drain.md"
line = 104
claim = "Required checks left not run: the drain mints a fix task before the gate for a project-required check a worker recorded not-run"

[[source]]
path = "claude/skills/implement-v2-engine/references/drain.md"
line = 132
claim = "The drain's agents audit already allows a worker's narrow cargo test or nextest -E test() run, and a gate runner narrowed to a held spec file"

[[source]]
url = "https://github.com/rust-lang/cargo/blob/master/doc/book/src/reference/unstable.md"
claim = "fine-grain-locking (tracking issue 4282) is still unstable; Cargo locks the whole build cache per invocation (via Context7, 2026-12-06)"
```

## Answer

- **Today.** The tool does not forbid it. The workers' own prose does. `plan-worker-{lite,deep}.md:84` forbids any `Run by: gate` check, and `:86` says only a fix or diagnose row owns a building check. Mechanically, `emit.rs:752-756` gives `builds = true` to any row whose accept entry has `run_by = "worker"` and `writes_build = true`, and `schema.rs:343` accepts that pairing. The drain's audit (`drain.md:132-134`) already allows narrow test runs. Two reference docs still say the pairing is refused (`plan.md:577`, `tasks-write.md:153`), and that is wrong.
- **The `builds` slot is coarse.** `canStart` (`implement-v2-milestone.js:313-317`) starts a builds row only once the pool is empty, and starts nothing else while one is ready. The pool is therefore exclusive for that worker's whole run, about 4.5 min on average, not just the seconds its check takes.
- **Format and lint on the worker's own files** build nothing and take no lock. They are blocked only because the worker view (`view.rs:495-553`) prints no milestone gates. A worker learns a per-file form only from the project's CLAUDE.md (`:84`). A plan field giving the per-file form of a gate, expanded over the task's own files and printed as a worker-run check, costs no pool time.
- **A worker-called verb** has to do these things:
  - Resolve the task's own checks: its worker-run accept entries, its new-test accept entries, and the per-file gate forms over its files.
  - Run them through `gate run`'s process-tree launcher with a timeout.
  - Serialise only the building checks, under one repo-scoped lock.
  - Mark failures whose diagnostics name only other rows' files as sibling noise.
  - Record pass, fail or not-run in the attempt itself rather than leaving that to the note.
  - Be added to the pre-flight's required verbs.
- **Cost for cargo.** Cargo 1.100.1 already serialises builds on its build-dir lock, because fine-grain locking is unstable. A lock held only around each check therefore costs one warm narrow run (1-3 s; 37-40 s cold) per waiting check. The `builds` slot costs whole worker runs of serialisation. A pre-gate sweep costs one batch after the pool drains (one build, then 1-3 s per check), but a fresh fix dispatch, not the worker that made the slip, does the fix.

## Findings

- **Library/API or file**: `claude/agents/plan-worker-deep.md:84-88` and `claude/agents/plan-worker-lite.md:84-88`, section "Checks"
- **Source**: file:line; `.implement-v2-runs/postmortem-2026-12/01-gates.md:58-75`, `07-workers-review.md:200-211`
- **Evidence-grade**: high
- **Finding**: The ban on a worker running its own new tests is in prose only, and it is what let D, E and F fail round 0 on tests their workers recorded `not-run`.
- **Details**: Line 84 forbids every `Run by: gate` check. Line 86 limits a building `Run by: worker` check to "a fix or diagnose row". Line 88 allows a narrow check only when the project's CLAUDE.md names it. In the private project, 43 of 84 dispatches broke the rule anyway, and the workers that obeyed it are the ones whose tests failed at the gate. The drain audit (`drain.md:132-134`) already allows a worker's filtered `cargo nextest run -E 'test(...)'` and a runner narrowed to a spec file the worker holds.
- **Counter**: A tomlctl or Workflow check that refuses a worker's narrow test run would make this more than prose. None was found in `emit.rs`, `schema.rs::owner_problem` or `agents audit`'s allow clauses (`drain.md:130-134`).
- **Impact on plan / report**: Change the worker prose whichever runner option is chosen. The rule should say what is the worker's: its new or changed tests, run narrowly, plus per-file format and lint. It should say what stays the gate's: whole suites.

- **Library/API or file**: `tomlctl/src/plan/emit.rs:752-756` (`Dispatched.builds`); `claude/workflows/implement-v2-milestone.js:309-317` (`builds`, `buildWaiting`, `canStart`)
- **Source**: file:line
- **Evidence-grade**: high
- **Finding**: Option F2 needs no code: any row whose new test is marked `run_by = "worker"`, `writes_build = true` already gets the exclusive slot. But that slot serialises the whole worker run, not just the check.
- **Details**: `builds` is true when any accept entry has `owner() == RUN_BY_WORKER && writes_build`, with no fix-row condition. `schema.rs:343-391` does not refuse that pairing, and the test at `schema.rs:2759-2767` asserts it is allowed. In the Workflow, a builds row starts only when `inFlight.size === 0`. While one is ready, `buildWaiting()` stops all new starts, so the pool drains first. With about 4.5 worker-minutes per dispatch (`07-workers-review.md:51-60`), each such row costs its whole run of lost concurrency. The private project reached only 1.2x concurrency anyway, so the cost there would have been small. A wide milestone would pay roughly N rows times their full run time.
- **Counter**: The cost would be negligible if the planner seldom marked rows `builds`, or if milestones were linear chains anyway. The private project's data (B fully serial, 1.2x overall) shows that is often true, so this is a cost bound, not a measured loss.
- **Impact on plan / report**: Use the existing slot as the stopgap. Do not make it the design for "every row that adds a test", because the lock it really needs spans seconds, not minutes.

- **Library/API or file**: `claude/skills/tomlctl/references/plan.md:577` (`plan/accept-owner-invalid` row) and `claude/skills/tomlctl/references/tasks-write.md:153` (`spec` row)
- **Source**: file:line against `tomlctl/src/tasks/schema.rs:343-391` and the test at `:2759-2767`; `tasks-store.md:125` states it correctly
- **Evidence-grade**: high
- **Finding**: Two references say `run_by = "worker"` on a building check is refused or an error. The code has accepted it since the reproducer change, so the docs would steer a planner away from F2.
- **Details**: `owner_problem` checks the `run_by` vocabulary, `effect`, `look`/`states` and the `covered`/`covered_by` pairing, and nothing else. `git log -S` puts the asserting test at `ff54cd7d`. Fix it by deleting the "worker on a check whose writes_build is not false" clause from both rows.
- **Counter**: A refusal elsewhere, such as in the `tasks add-many` parser, would make the docs correct. `rg "is not .false"` over `tomlctl/src` found no such message.
- **Impact on plan / report**: A small docs fix to make in the same milestone as any F2 or verb work.

- **Library/API or file**: `tomlctl/src/plan/view.rs:495-553` (`worker`) and `:821-850` (`spec_block`)
- **Source**: file:line; `01-gates.md:457-465`
- **Evidence-grade**: high
- **Finding**: The worker view shows a task's accept checks and no milestone gate, so a worker cannot find the per-file form of the gate's format or lint check. Rounds A and C (5-6 min each) were lost this way.
- **Details**: The view prints `Check`, `Writes build` and `Run by` for each accept entry, and nothing from the milestone's `gates`, `gate_reruns` or `gate_probes`. `plan-worker-*.md:84` runs a single-file format check only "when the project's `CLAUDE.md` names" one. A `gate_files` entry beside `gate_reruns` (shaped `<gate> :: <template with {files}>`, filtered to the task's files by a glob) would let the view print a worker-run check. Per-file rustfmt, oxfmt and oxlint build nothing, so they need no slot and no lock. `cargo clippy` cannot be narrowed to a file, but it is already the worker's compile check, capped by `max_compile_parallel` (`implement-v2-milestone.js:305-307`).
- **Counter**: If the worker view printed gate metadata in a path not read here (`task_block` or `findings_block`), this would be wrong. Neither prints milestone fields, but `task_block` was not read line by line.
- **Impact on plan / report**: Format and lint is the cheapest piece and fully parallel-safe. It needs a milestone field, a `plan milestone add|update` flag, a view line and `schema_version` handling.

- **Library/API or file**: cargo 1.100.1 (`cargo --version`), cargo-nextest 0.9.133; `claude/workflows/implement-v2-milestone.js:305-317`
- **Source**: Context7 `/rust-lang/cargo` "fine-grain-locking" (unstable.md, tracking issue 4282), queried 2026-12-06; `01-gates.md:113-114`
- **Evidence-grade**: medium (the timings are the private project's, on one fast Linux machine; Windows under AV is 5-10x slower per CLAUDE.md)
- **Finding**: For a lock-sharing runner, a lock held only for the duration of a check is the cheapest way to let the worker who made a slip fix it. Cargo already serialises concurrent builds, so an explicit tomlctl lock adds ordering and a timeout, not new contention.
- **Details**: Pool-time cost per option:
  - (a) Per-file format and lint: zero.
  - (b) A tomlctl check verb under a repo lock: queueing for one warm narrow run per waiter (1-3 s, 37-40 s cold). Workers that do not build keep editing.
  - (c) The `builds` slot: a whole worker run, about 4.5 min, with nothing else in flight.
  - (d) A pre-gate sweep: one build plus 1-3 s per check after the pool drains, with no sibling noise because the tree is quiet. The fix then goes to a new dispatch, which costs a launch, premise probes and a drain, though not a gate round.

  The verb's main risk is the shared working tree: a narrow test compiles siblings' half-finished edits. So it has to classify failures by the files they name (`siblings:` from `workerPrompt`, `implement-v2-milestone.js:182-193`) and report sibling-only failures as not-mine rather than fail. Beyond that, the verb needs: the task's resolved checks (worker-owned accept entries, new-test accept entries, `gate_files` expansions); `gate run`-style process-tree launch and timeout (`tomlctl/src/gate/run.rs`); a lock file under `.implement-v2-runs/<slug>/`; results written to the attempt record, so the drain's "Required checks left not run" (`drain.md:104-118`) reads evidence rather than the worker's say-so; an allow clause in `agents audit`; and a place in the carrier pre-flight's required-verb list.
- **Counter**: If cargo stabilised fine-grain locking at the installed version, or the project gave each worker its own `CARGO_TARGET_DIR`, there would be no shared lock and cost (b) would fall to zero. Context7 shows the feature is still unstable on master. A per-worker target dir costs a cold build each, 37-40 s and 3.3 GB per `01-gates.md:429`.
- **Impact on plan / report**: Recommend (a) plus (b) to the planner, with (c) as a stopgap that needs only the prose change, and (d) as the fallback for runners the verb cannot attribute. A verb is `needs-plan`: a new store field, a lock, attempt-record writes, audit rules and pre-flight all move together.

Coverage: read in full `01-gates.md` §1.2, 2 (G2), 3 (option F), 4.5; `plan-worker-deep.md:60-109`, the deep/lite diff; `implement-v2-milestone.js:1-40, 182-199, 290-362`; `drain.md:100-134`; `view.rs:495-553, 812-850`; `emit.rs:740-770`; `schema.rs:329-391, 2750-2775`; `tasks-store.md:115-130`. Checks: `rg` for `builds`, `Writes build`, `writes_build` and the stale refusal message; `git log -S` on the schema test; `cargo --version`. Ruled out: G1 (subsumed gate lists) and G3 (the Haiku gate loop), which belong to sibling lenses. A recommended runner adapter table is left to Option B's lens. Not read: `gate/run.rs` internals and `task_block`.
Searched: Context7 `/rust-lang/cargo` "build directory lock / fine-grain locking", 2026-12-06. The newest dated item seen was build-dir stabilised in 1.91 and the layout changed in 1.100. There were no dead ends.
