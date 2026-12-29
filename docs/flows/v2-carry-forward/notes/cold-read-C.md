Verdict: not as written: four points stop a worker (two in task 18, one each in tasks 20 and 60) and one claim in task 59 is false; tasks 19, 21, 30 and the rest of 59 are actionable.

```toml sources
read_at = "338143d5625eb21cd4bb8551357154c373f23955"
dirty = []

[[source]]
path = "tomlctl/src/backlog/mod.rs"
line = 26
claim = "`query` is a private module of `backlog`, with no re-export of anything in it"

[[source]]
path = "tomlctl/src/backlog/query.rs"
line = 220
claim = "`touches` is a private function of that private module"

[[source]]
path = "tomlctl/src/tasks/milestones.rs"
line = 209
claim = "`hold` rewrites a `started` milestone other than the pick to `held`"

[[source]]
path = "tomlctl/src/plan/checkpoint.rs"
line = 72
claim = "`plan checkpoint` reads milestone states from that schedule"

[[source]]
path = "claude/skills/apply-engine/SKILL.md"
line = 158
claim = "the apply flow opens a brief with `plan open`, says it has six sections and fills only the four required ones"

[[source]]
path = "tomlctl/src/plan/check.rs"
line = 434
claim = "an empty brief section is an error finding of `plan check`"

[[source]]
path = "tomlctl/src/plan/target.rs"
line = 489
claim = "`review_delta` compares each key with the latest finished run that holds it"

[[source]]
path = "tomlctl/src/review/runs.rs"
line = 437
claim = "a run without `rechecks` digests only the keys the plan holds now"

[[source]]
path = "tomlctl/tests/review_reproduce.rs"
line = 43
claim = "the fixture's findings are defects already"

[[source]]
path = "tomlctl/tests/plan_emit.rs"
line = 2070
claim = "this fixture makes a finding a cleanup by default"

[[source]]
path = "tomlctl/tests/plan_next.rs"
line = 161
claim = "this fixture makes a finding a cleanup by default"
```

## Unactionable

1. **Task 18, uncallable code.** Precedent "extend tomlctl/src/backlog/query.rs::touches, made visible to the plan verbs". The function sits in `mod query;`, which is private in `tomlctl/src/backlog/mod.rs:26`, and nothing re-exports it. `plan/checkpoint.rs` is outside `backlog`, so raising the visibility of `touches` in `query.rs` alone does not let it be called. The missing edit is in `tomlctl/src/backlog/mod.rs` (`pub(crate) mod query;` or a re-export), which is not in the task's files. What is missing: that file in `files`.

2. **Task 18, what a `held` milestone counts as.** "on the milestones left that are not `started`, `unstamped` or `elaborating`". `hold` in `tomlctl/src/tasks/milestones.rs:209-218` rewrites every `started` milestone other than the pick to `held`, and all of them while any milestone is unstamped. It does the same to a `runnable` one. So a milestone with work under way can carry the state `held`, pass this filter, and have its rows reported as changes, against D23 ("Count only milestones that are not started"). Leaving `held` out instead would drop milestones not started. What is missing: that a `held` milestone is told apart by its rows, or another rule.

3. **Task 20, the apply flow's brief.** "Add `Request` as the first of `BRIEF_SECTIONS`", and `plan check` reports it when the heading stands empty. `/apply` opens its new flow with `plan open` too, and `claude/skills/apply-engine/SKILL.md:158-165` says the brief has six sections, fills the four required ones and allows only Background and Unknowns to stay empty. After this task that brief holds an empty `## Request`, which is an error of class `plan/brief-section-empty` and keeps the plan at stage `open`. The task lists the pages that change and leaves only the plan engine's pages to milestone D; the apply page is in neither list, and no task of milestone C or D holds that file. What is missing: who edits it, and what an apply flow writes under Request (or that it removes the heading).

4. **Task 60, what settles the change besides a re-check.** "a re-check that covers such a key records it with the hash of JSON null, so that a finished re-check settles it". Two other plan-family runs are not covered:
   - A later full review. `start_digest` returns the current digest for it (`tomlctl/src/review/runs.rs:437`), which lacks the key, so the latest run holding the key is still the older one, and the removal goes on showing after the whole plan was reviewed again.
   - A small review with `recheck_milestone`, which task 19 makes digest exactly the targets printed, the keys the digest holds now. It leaves the change standing too.

   What is missing: whether these runs also record the null hash, or whether the change is meant to outlive them.

## False premises

1. **Task 59**: "The fixtures of plan_emit.rs, plan_next.rs and review_reproduce.rs make every finding a cleanup by default". True of `tomlctl/tests/plan_emit.rs:2070` and `tomlctl/tests/plan_next.rs:161`. Not of `tomlctl/tests/review_reproduce.rs`, whose two seeded findings are `kind = "defect"` (lines 43 and 59) and which does not contain the word cleanup. That file needs only the new cleanup cases, so the claim costs a search and does not stop the task.

## Check commands

Premises, run at the commit above. All hold.

| Task | Premise | Result |
|---|---|---|
| 18 | no `"direction"` or `DIRECTION` in checkpoint.rs and stage.rs | exit 0 |
| 18 | `touches` is private in backlog/query.rs | exit 0 |
| 18 | `Attempt` has a `run_id` and no `Datetime` | holds: the `Datetime` search exits 1, and `run_id: String` was read in the struct |
| 19 | recheck.rs has `long = "run"` and no `milestone` | first search exits 0, second exits 1, as wanted |
| 19 | `state.finished_runs.push(run.id);` in plan/store.rs | exit 0 |
| 19 | `fn decision_reach` in plan/view.rs | exit 0 |
| 20 | `BRIEF_SECTIONS: [&str; 6]` in plan/open.rs | exit 0 |
| 20 | `section_has_content` and `empty_sections` both exist | exit 0 |
| 21 | `probe.at != head` in plan/emit.rs | exit 0 |
| 21 | `HEAD` is hashed in gate/run_list.rs | exit 0 |
| 21 | the probe is handled in four task store files | holds, read by one search over the four names |
| 30 | none of the five names is taken | exit 0 |
| 59 | `let mut ok = !wanted.is_empty();` in reproduce.rs | exit 0 |
| 59 | the pipeline accepts a unit with no route | first search exits 0; the `isChecker` line was read at review-pipeline.js:271 |
| 59 | only review/store.rs names `checker_settles` | exit 0 |
| 60 | `SURFACES if !spec.surfaces.is_empty()` in plan/milestone.rs | exit 0 |

Accept checks that build nothing. Each fails now because its change is missing, and none printed anything.

| Task | Check | Result |
|---|---|---|
| 20 | `grep -q '## Request' tomlctl/tests/plan_view.rs` | exit 1 |
| 20 | `grep -q '"Request"' tomlctl/src/review/tier.rs` | exit 1 |
| 21 | `! grep -q 'fn checkable' tomlctl/src/plan/emit.rs` | exit 1 |
| 30 | the loop over the five names in mod.rs, the README and capabilities.md | exit 1 |
| 59 | `! git grep --untracked -qwE 'checker_settles\|ROUTE_CHECKER' -- tomlctl/src` | exit 1 |
| 60 | `! grep -q "taking out a milestone's last surface" claude/skills/tomlctl/references/plan-surface.md` | exit 1 |

No check covers a path that a later task of the milestone still has to clear.

## Coverage

- Read: the worker views and file lists of tasks 18, 19, 20, 21, 30, 59 and 60. The milestone holds no `ui_states`, and no task view has a Surface section. Every view cites `design/direction.md#milestone-c`.
- Code read in the parts the tasks rely on, not whole: plan/checkpoint.rs, stage.rs, target.rs, view.rs, store.rs, next.rs, probes.rs, emit.rs, check.rs, open.rs and milestone.rs; backlog/mod.rs and query.rs; review/recheck.rs, runs.rs, store.rs, reproduce.rs, schedule.rs, stats.rs, fields.rs and tier.rs; gate/mod.rs and run_list.rs; flow/tracking.rs; tasks/schema.rs, add.rs, update.rs, remove.rs, show.rs and milestones.rs; the named tests; and the reference pages, by search.
- Precedent: task 18 has two `call` entries, `minted_since` and `overlaps`, and both can be reached. The other tasks have only `extend` entries, all in files they hold.
- For task 21, every place that builds the task store's `Probe` is in a file the task holds.
- Not run: the `cargo nextest` accept checks, which build the crate and are the gate's. Their test names do not exist yet, apart from the two falsifiers of task 20 and the `capabilities::` guard of task 30, so whether those pass today is not checked here.
- The files task 28 is to change were not read for contract C5.
