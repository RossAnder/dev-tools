# tomlctl-audit-fixes

## Intent

Make `tomlctl` record v2 runs truthfully and let the orchestrator do every routine step through a verb, so a run never records a failed gate as passed, never drops files from a milestone's lane or commit, and never makes the orchestrator write a store or a throwaway script by hand. The cases come from the 2026-12 usage audit (`docs/ideas/v2-usage-audit-2026-12.md`, sections 1 and 2) and five open backlog items; the engine skills are updated in the same plan so they reach for the new verbs.

The user chose four groups (2026-12-02):

- **Gate and lane correctness.** A gate block `plan run gate --blocks` cannot read is refused, never skipped, and the `verification` agent writes the blocks file itself in the exact format, so nothing is hand-copied (both, by the user's choice). A folder entry in a task's `files` owns every file beneath it in `plan emit lane-check`, `plan emit commit-paths`, the pre-flight clean-tree check and `plan drift` (B-2e07a310; the user chose "folder owns what's under it" over refusing folders). `lane-check` reports out-of-lane edits under `docs/flows/<slug>/` outside `notes/run/` (B-b86f492c). `plan contract` and `plan handover set` take `--new` (B-2ec98cd6).
- **Missing run verbs.** Reopen a handover; `plan run report` replaces rather than appends; the closing report's audit, handover and ignored-path rows built by a verb rather than written by hand; a duplicate-linked advisory can be resolved; `capabilities --require <features>` checks a list in one call; `tasks update` accepts a spec carrying its own `probe` and offers `--dry-run`; a capability feature for `tasks show` taking a ref (B-b6b634d7).
- **Query friction.** `--select` / `--get` naming a field from a section that is not shown (e.g. `detail`, printed only with `--with body`) includes that section instead of failing; a header field is reachable without `--header`; the skill's own `--omit body` example works.
- **Review verbs.** A review run's head defaults to HEAD, or the run can be re-scoped without restarting; converting an advisory checks the 160-character summary cap when the conversion is composed; `review schedule --constraint` replaces the apply engine's hand-built constraint scripts; the Linux-only `review_cells::propose_out…` failure (B-3c6324e2) is fixed.

## Non-goals

- glimpse changes (the v2 findings feed, the Plan tab, recording the model, relative transcript paths): their own plan.
- The run-loop and dialogue work: the plan-review re-check cap, fix-round and base reruns, CI-matched gates, the question and report rules, context trimming, the question-guard mod. Their own plan, after this one.
- The verification agent's `dotnet test` parsing and `keep_going` handling (R7), the base-tree verb (R4) and stopped-gate cleanup (R5): run-loop plan.
- ui-capture probe fixes (R13, B-7106068f).
- The audit's other hand-work cases (section 2): the throwaway script that parses a Workflow's return (a Workflow return that always carries `escalations`), defaulting `/apply-v2` to the last triage's picks, the per-plan flow-store tracking question, and recording answers and gate logs durably. They belong to the run-loop plan.
- Changing what any existing verb outputs beyond what a listed fix needs.

## Scope budget

tomlctl source, its tests, its `README.md` and its reference docs under `claude/skills/tomlctl/`; the `verification` agent; the engine-skill lines that name the changed or new verbs (`implement-v2-engine`, `apply-v2-engine`, `review-v2-engine`, `plan-v2-engine`), the `same_as` section of `review-v2-method`'s `SKILL.md`, and the carriers' capability pre-flights; the milestone Workflow's rolling pool (`claude/workflows/implement-v2-milestone.js`) and its harness test (`claude/workflows/tests/harness.test.mjs`). One tomlctl minor version bump, reinstalled at the end.

## Success criteria

- A gate run whose blocks file holds any block tomlctl cannot read is refused with the line it could not read, and a failed command can no longer be recorded as a pass.
- In a milestone whose task lists a folder, every changed file under that folder is in the lane and in the work commit's path list, `plan drift` reports that task as affected by it, `lane-check --preflight` counts it as the task's own, and no path outside the milestone's entries and granted paths is.
- An edit under `docs/flows/<slug>/` outside `notes/run/` made during a run shows up as out of lane, unless an `elaborate:<id>` or `review` run of the same flow overlaps the run, when it is listed under `elaborating` instead.
- Each case listed under Intent that made the orchestrator write a store by hand or a throwaway script has a verb or flag, and the engine skill that hit it names that verb.
- The query cases that failed in the audit (`--select … detail`, `--get ok`, `--omit body`) succeed.
- The five backlog items are resolved; `tomlctl` is reinstalled and the carriers' pre-flights require the new features.
- A flow-bound review started after a commit that follows the newest task commit stamp and touches a stamped file includes that commit in its scope with no restart; an advisory linked as a duplicate settles with its target; an advisory converted without a summary of its own is not refused on the summary cap.

## Background

The 2026-12 usage audit read 46 v2 sessions in five repos. Session evidence for each case is in its sections 1 and 2; the false-pass gate is reportdesignkit `4da939bf` 2026-11-24.

**B-2e07a310.** Seen on reportdesignkit's private-release flow, milestone A (2026-12-02). Task 1 (an npm scope rename) held directory entries in files: packages, apps, scripts, docs/adr, docs/design, .changeset. plan approve, plan check and launch-args all accepted them, and the Workflow dispatched them. But lane-check listed all 1,353 changed files under those directories as out_of_lane with empty rows, so clean stayed false on every drain. commit-paths --for work printed only the 20 exact-file paths and put the six directories under unmatched, so a milestone commit staged by the verb would have dropped 1,353 of its 1,373 files. lane.rs filters uncommitted paths by set membership in the lane (around line 453), and commit_paths.rs matches with files.contains(normal_path(path)) (around line 100). commit_paths.rs already has a dirs/starts_with holder for the flow directories (around line 149), so that shape exists to reuse.

Evidence: `notes/backlog-B-2e07a310.md`

**B-b86f492c.** Found by the commit-paths investigation of implement-v2-run-hardening: lane-check reuses uncommitted_files, which drops every path under docs/flows/<slug>/ before row matching. That plan leaves the skip alone on purpose (its decision D3); a fix would pass lane-check a narrower skip, such as notes/run/ only.

Evidence: `notes/backlog-B-b86f492c.md`

**B-2ec98cd6.** plan decide gained --new (refuse a row carrying an id) and an updated key for B-16aaaaae; upsert_contract and upsert_handover have the same shape and were left out of that fix on purpose. Fix: the same flag and updated key on both verbs, under one capability feature, and pass --new where the plan-v2 engine writes new contracts and handovers.

Evidence: `notes/backlog-B-2ec98cd6.md`

**B-3c6324e2.** Seen 2026-11-22 on Linux: review plan --propose --out is refused because the run directory .review-v2-runs/scope-t/U1 does not exist yet when the write guard canonicalises the target. The test uses std::os::unix symlinks, so it never runs on Windows. Fix direction: create the run directory before the guard canonicalises the target, or have the test create it as a real run would.

Evidence: `notes/backlog-B-3c6324e2.md`

**B-b6b634d7.** tasks show now takes a ref or task:<ref> (B-2cc7fc67) and review-verifier.md tells the verifier to pass one. A stale installed binary refuses a ref with a clap exit 2. Advertise a feature and require it in the review-v2 carriers' pre-flights, as plan_decide_new is for plan decide --new.

Evidence: `notes/backlog-B-b6b634d7.md`

## Unknowns

- gate-blocks: How does `plan run gate --blocks` parse a blocks file today, which malformed shapes did the verification agent's output take in the audit (reportdesignkit `4da939bf`, `6dc30061`, `4ab59a33`), and how can the `verification` agent (tools Bash, Read, Grep) write the blocks file itself in exactly the format the parser accepts?
- folder-entries: Which code paths match a task's `files` entries against changed or uncommitted paths (`plan emit lane-check`, `plan emit commit-paths`, the implement-v2 pre-flight clean-tree check, `plan drift`, launch-args file disjointness, `plan check`), and how should a folder entry be recognised and matched in each, including the `docs/flows/<slug>/` skip that hides out-of-lane edits (B-b86f492c)?
- run-records: Which `plan.toml` writes does the implement-v2 close make by hand (the needs-human report's audit, handover and ignored-path rows; reopening a handover; `plan run report` appending a second row), what does tomlctl already hold to build them, and what verb or flag shape would replace each hand write?
- review-gaps: Why can an advisory linked as a duplicate not be resolved (`review verdict` refuses advisories), where should the 160-character summary cap be checked when an advisory is converted, how does `review run start` pick its head and what made a run miss the latest commit, what does the apply-v2 engine's "Project constraints" step build by hand that a `review schedule --constraint` flag could take, and why does `review_cells::propose_out_lands_in_the_runs_root_and_refuses_one_linked_outside` fail on Linux (B-3c6324e2)?
- query-friction: How do the output options resolve `--select` / `--get` paths against a verb's sections (`--with body`, `--header`), what would it take for a path naming a field of an unshown section to include that section, why does `tasks show … --omit body` fail, why does `tasks update` refuse a spec carrying its `probe`, and what would `tasks update --dry-run` and `capabilities --require <features>` take?
- drain-ceiling: settled, `claude/skills/implement-v2-engine/references/drain.md` is 347 lines (2026-12-02), already split since B-f19fe703 was filed, so no split is needed first.
