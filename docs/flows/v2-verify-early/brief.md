# v2-verify-early

## Intent

- The user, 2026-12-06, on the private project's run: "excessively long verification command lists at
  checkpoints instead of smartly consolidated commands".
- The user, in the interview: "its the excessive time where most failures are silly lints, formatting,
  or flakes. Such things should be caught separately and earlier - not during a long verification run."
- The user, during Design: "can we allow a formatting tool to apply formatting changes directly instead
  of checking formatting and then manually editing?"
- So: a trivial failure (a format slip, a lint, a flake, a test its own author never ran) is caught
  where the work is done, cheaply and at once, and a long verification run is spent only on what it
  alone can find.
- B-44dc96b7: the plan lane check refuses any worker write target that has a .sha256 sidecar beside it, so a worker cannot be granted .claude/ui-capture.toml even though the UI layout step assigns it that write
- B-17e650ab: gate base add refuses to link a folder the clean checkout already holds, so a base tree cannot receive ignored files that live beside tracked ones and the base rerun is skipped

## Non-goals

- The visual pass, builder captures, inspectors and controls: plan 2, `v2-visual-loop`.
- Backlog folding, shared seams, consolidation rows, review per milestone, pool parallelism, task size
  and orchestrator context cost: plan 3, `v2-carry-forward`.
- Which gates a project declares. CI parity stays the rule for what a milestone must pass; this plan
  changes when and how those commands run, not which ones.
- The v1 carriers (`/implement`, `/review-apply`, `/optimise-apply`, `/tdd`) and their use of the
  `verification` agent.

## Scope budget

Three or four milestones over `tomlctl` (the `plan`, `tasks` and `gate` groups), the two plan-worker
agents, the `verification` agent's v2 use, the milestone Workflow script, and the plan and implement
engines' references. A change that needs a new plan-store shape is in budget where a success criterion
needs it. Launch ceremony, output-flag friction and close-report noise (digest rows O2 to O4) are in
only if they fit after the criteria below are met.

## Success criteria

1. A format or lint slip in a file a task touched is caught and fixed when that task finishes, by the
   task's own worker, and never reaches a milestone gate. A formatting slip is fixed by the formatter
   itself, applied to the task's own files, with no hand edit.
2. A test a task wrote or changed has run and passed before the milestone's gate starts.
3. The long verification run starts only after the cheap checks have passed, so a failure in it is a
   failure of behaviour.
4. A flaky failure is told apart from a real one without a fix round and without rerunning the whole
   list.
5. A gate takes about as long as its commands do, and a test runs a second time in one gate only in a flaky narrow rerun, a transient retry, a fix form's recheck, the task tier's backstop for a check its worker did not pass fresh, or two of the milestone's own gates that both select it.
6. Every test an accept check names in a form the tooling can read is proved to exist and to have run
   and passed. A check it cannot read is handled as it is today: a gate-owned one stays a command, and a `covered` one stays trusted unproved and the plan check names it.
7. One run of a suite the tooling recognises shows all of its failures, whatever form the plan wrote it
   in. A suite it cannot read is named by the plan check.
8. A base rerun works when ignored files sit beside tracked ones, leaves nothing behind in the
   repository, keeps only its one reused tree in the cache folder until the flow ends, and is skipped
   when it could tell nothing.
9. A worker is never parked by a write the plan itself assigned to it.
10. A worker's view carries the decisions bound to its task and is read whole.
11. Replayed against a plan shaped like the private project's milestone B, the gate list is the milestone's own
    gates and no more. Of that run's six first-round failures, the five that were a format slip, a lint
    or a test its own task wrote are each caught before the gate by a check this plan adds; the sixth,
    an existing test the milestone broke, is found by the suite in one run that shows every failure,
    and is told apart from a base failure without a second attempt. The replay uses an invented fixture
    with the same shapes; none of the private project's content is committed.

## Background

Plan 1 of three from the post-mortem of one flow of a private project
(2026-12-05 and 12-06, run on dev-tools `923b8f4a`). `notes/postmortem-digest.md` lists every finding
and its plan; this plan takes sections 1 and 2 (G1 to G9, W1 to W3) and, budget allowing, O2 to O4.
The full evidence is the raw reports `01-gates.md`, `05-implement.md`, `06-planning.md` and
`07-workers-review.md`, kept on the authoring machine only in the git-ignored
`.implement-v2-runs/postmortem-2026-12/`.

What the run showed:

- All six first gate rounds failed and none needed a second fix round. Causes: a formatter slip in one
  new file (A), a linter rule in one new file (C), new tests with a wrong setup or assertion that their
  workers had recorded as not run (D, E, F), and in B an environmental base failure followed by two
  tests the milestone broke that fail-fast had hidden.
- The worker rule forbids running a check marked for the gate (`plan-worker-deep.md:84`, the same line
  in `plan-worker-lite.md`), and a test command is gate-owned by default because it builds
  (`tomlctl` `references/tasks-store.md:120`). In A and C the planner had written "run your spec before
  returning" into each task and those milestones failed only on format and lint.
- 163 of 164 gate-owned accept commands extend a whole-suite gate of the same milestone; `covered_by`
  was used 0 times in 299 checks. 16 full-list runs launched 535 commands, 426 of them redundant.
- The commands are cheap on that machine (warm nextest 5 s, vitest 13 s, a narrow filter 1 to 3 s). The
  `verification` agent's loop costs 4 to 6 s per command: about 20 minutes of commands took 79 to 88
  minutes of agent time. The loop also drifted: a duplicated block refused by `plan run gate`, a
  "BLOCKED" return, improvised files in a run directory.
- After a fix round the engine reran the full list every time (the whitespace-only carry of
  `tomlctl/src/plan/gate/list.rs:36-73` never fired), and UI milestones ran it a third time as the
  closing gate, Rust commands included, after web-only fixes.
- Suite gates ran with the runner's fail-fast on; the plan stored no `gate_reruns`, so a narrow rerun
  held the suite whole and the agent's flaky retry had no template.
- Base rerun: one decisive result in six milestones. `gate base add --link` refuses a path the checkout
  holds (`tomlctl/src/gate/base.rs:68-78`), nothing checks the declaration at plan time
  (`tomlctl/src/plan/milestone.rs:145-153`), the tree sits in the scratchpad on tmpfs
  (`implement-v2-engine/references/gate-fix.md:20-26`) and a cold build hit the quota, and test databases
  were left behind. In three milestones the failing file was new, so the rerun could tell nothing.
- The refused write: `tomlctl/src/plan/holders.rs:102-110` refuses any `writes` target with a sidecar,
  while `plan-v2-engine/references/ui-layout.md:83` and `implement-v2-engine/references/requests.md:53`
  give that write to a worker. Two parks, one of them a six-hour stall overnight.
- Worker views are 78 to 83 KB; decisions bound through shared files are 70 to 85% of a view
  (`tomlctl/src/plan/view.rs:517-527`, `:651-668`). 31 of 84 passed the output cap and 23 workers then
  skipped the decision bodies.
- Nine dispatches rewrote tracked files with `sed -i`, heredocs or scripts and four ran the formatter
  in write mode over a whole crate; one caused gate A's failure.
- This was partly known: dev-tools backlog B-56a8a9ff (2026-11-10) recorded the redundant accept reruns
  and was resolved by the opt-in `covered` mark, which this planner never used; and `covered` drops the
  proof that the named test exists (`list.rs:177`). The user declined a drain-time judgement rule then;
  a plan-time mechanical check is a different thing.
- On flakes: this run's logs show one flaky-test backlog row and one environmental base failure, so the
  evidence here is thin. The criterion stands on the user's experience across runs; Investigate should
  find what a flake costs today.

Options the gate investigator laid out (report `01-gates.md`, section 3): (A) a deterministic
`tomlctl gate run-list` that runs a command list in one process tree and writes the logs and blocks the
agent writes today; (B) accept entries that assert `expect_tests` patterns against the suite's own
result listing through a small runner-adapter table, with project overrides; (C) one union filter per
runner, not recommended; (D) a `plan check` class for an accept check that extends a milestone gate;
(E) the planner rule and its worked example rewritten; (F) workers run their own narrow tests: by
default for runners that take no shared lock, through the existing exclusive build slot for those that
do, or through a pre-gate sweep whose failures go back to their own task outside the round count. Also:
per-file forms of format and lint gates printed in the worker view, gate `roots` so a later run skips
commands no fix touched, a base overlay of untracked files with a plan-time check and a dry run, a base
root off tmpfs, and no base rerun when every failing file is new or changed in the milestone.

**B-44dc96b7.** Seen in a private project's flow (2026-12-05/06, its backlog row B-c4509b12): two UI tasks parked on the controls list in .claude/ui-capture.toml and milestone D stalled about six hours overnight. holders.rs treats any file with a sidecar as tomlctl-only; plan-v2-engine references/ui-layout.md and implement-v2-engine references/requests.md hand that write to a worker, and both plan-worker bodies name the file as their example of a write to ask for. Workaround: the orchestrator sets the controls key itself with tomlctl set-json after asking the user, then relaunches the task; that rewrites the sidecar, so the refusal recurs. Fix either by making the controls list an orchestrator write declared at plan time, or by letting a granted writes target through when the grant names it.

Evidence: `notes/backlog-B-44dc96b7.md`

**B-17e650ab.** Seen in a private project's flow (its backlog row B-290dbe25): the plan's base declaration linked samples/, whose subfolders hold tracked config beside git-ignored statement files, so provisioning was refused in milestones B and D and D's failures were recorded as its own with no base run. Nothing checks a base declaration at plan time. The same runs also hit the scratch tmpfs quota on a cold build in the base tree and left nine test databases behind. Workaround: none short of copying the ignored files by hand. Fix options: overlay only the ignored files under a declared folder (per-file links), check the declaration against git ls-files at plan check, and keep the base tree off tmpfs.

Evidence: `notes/backlog-B-17e650ab.md`

## Unknowns

- early-checks: Where can a v2 task's cheap checks (format and lint on its own files, and the tests it wrote or changed) run so that the worker that made a slip fixes it before the milestone gate: what do plan-worker-lite and plan-worker-deep, the worker view's Run by and Writes build lines, the builds slot of claude/workflows/implement-v2-milestone.js and the drain allow today, what would a tomlctl verb that a worker calls to run its own task's checks need, and what does each option cost in pool time for a lock-sharing runner such as cargo? Evidence of the problem: .implement-v2-runs/postmortem-2026-12/01-gates.md sections 1.2, 2 (G2), 3 (option F) and 4.5.
- runner-adapters: For cargo-nextest, vitest, bun test, pytest and dotnet test (VSTest and Microsoft.Testing.Platform with xUnit v3), what does each emit as a machine-readable listing of test ids with outcomes, what is its run-everything flag, its narrow rerun form for a set of failed ids, its list-only command and its exit status when a filter matches nothing, on current documented versions, and what would a small runner-adapter table in tomlctl with project overrides need to hold? Start from .implement-v2-runs/postmortem-2026-12/01-gates.md section 3 and claude/agents/verification.md.
- gate-runner: What exactly does the verification agent do per command in a v2 gate (claude/agents/verification.md and its scripts, implement-v2-engine references gate.md and gate-fix.md, tomlctl gate run and reap, plan run gate with its blocks file), and what would a deterministic list runner in the tomlctl gate group have to take over (launch, timeout, extract, entry blocks, transient retry, narrow rerun, keep-going, reap) to replace the per-command model loop on Linux and Windows, and what stays with an agent or the orchestrator?
- flake-cost: How is a flaky test failure handled today from a v2 gate run to a fix round (verification.md's flaky and transient rules, gate_reruns, plan run gate, gate-fix.md, the base rerun), what does one cost in commands and minutes when the plan stored no rerun template, and what must a plan or a runner adapter store so that a narrow rerun settles a flake without a fix round? Use real cases from the gate records of dev-tools' own flows and from the logs that .implement-v2-runs/postmortem-2026-12/01-gates.md and 05-implement.md cite.
- view-binding: How does tomlctl plan view --for worker choose the decisions it prints for a task (tomlctl/src/plan/view.rs and the decisions' binds), why do shared hub files pull in decisions that do not bear on the task (in the private project's run 48 decisions printed where 10 were bound to the task, 78 KB views), and what binding or printing rule would keep every decision a task needs while dropping the rest, checked against real views of two or three tasks in dev-tools' own v2 flows and, if present, the private project's store in a sibling checkout? Evidence: .implement-v2-runs/postmortem-2026-12/07-workers-review.md and 06-planning.md.
- base-tree: How should tomlctl gate base (tomlctl/src/gate/base.rs, the milestone's base_links and base_copies, implement-v2-engine references gate-fix.md) bring untracked and ignored files into a base tree whose checkout already holds the folder, sit off the scratch tmpfs, clean up state a base run leaves outside the tree, and be dry-run at plan time, on Linux and on Windows without file symlinks, and when can a base rerun be skipped mechanically because every failing file is new or changed in the milestone? Evidence: .implement-v2-runs/postmortem-2026-12/01-gates.md sections 1.5 and 4.3.
- protected-writes: settled, by reading `tomlctl/src/plan/holders.rs` (`unwritable`): the sidecar clause takes any `.sha256` beside a target as proof of a store only tomlctl writes, but `.claude/ui-capture.toml` is a plain project config that gained its sidecar from a `set-json`, and a `writes` item is copied by tomlctl itself, so whether to let that copy through and refresh the sidecar, or to make the controls list an orchestrator write, is a Design choice and needs no investigator.
