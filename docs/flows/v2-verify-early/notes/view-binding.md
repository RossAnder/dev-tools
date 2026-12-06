Verdict: The bloat is not hub path binds but the task-id fan-out at tomlctl/src/plan/view.rs:654-661, where a decision bound to task X reaches every row sharing any file with X in any milestone. It brought 33 of the 48 decisions in the private project's task 31's view, 29 of them only through `web/scripts/capture.ts`. Keep the fan-out, which fix rows rely on (tomlctl/tests/plan_view.rs:1148), but limit it to the latest earlier row holding the shared file, and list the decisions it no longer prints in full as one line each. That cuts the decisions printed across the private project from 2628 to 1097, takes task 31 from 48 to 18, and keeps every gate-fix row's decisions.

```toml sources
read_at = "923b8f4ae4f2becf50f0bdd93e4df83dbd17ed36"
dirty = []

[[source]]
path = "tomlctl/src/plan/view.rs"
line = 518
claim = "The worker view prints in full every decision for which any binds entry satisfies bind_names, with no milestone scope, no order and no short form"

[[source]]
path = "tomlctl/src/plan/view.rs"
line = 651
claim = "bind_names: a task-id bind matches the row's own id, or any row sharing a normalised file with the bound task; a path bind matches when either path owns the other"

[[source]]
path = "tomlctl/tests/plan_view.rs"
line = 1148
claim = "The test pins the fan-out: a fix row 3 in milestone B holding src/a.rs sees D1, which is bound to task 1 in milestone A, and task 2 does not see it"

[[source]]
path = "claude/skills/implement-v2-engine/references/gate-fix.md"
line = 89
claim = "The gate-fix procedure reads a fix row's view and relies on it holding decisions bound to a task that holds one of the row's files"

[[source]]
path = "claude/skills/implement-v2-engine/references/gate-fix.md"
line = 75
claim = "A fix row's files are the files the failure points at, whichever task last wrote them"

[[source]]
path = "claude/skills/tomlctl/references/plan.md"
line = 419
claim = "The documented worker contract is 'the decisions whose binds reach the task'; the fan-out is not spelled out there"

[[source]]
path = "claude/skills/plan-v2-engine/references/write-and-prove.md"
line = 259
claim = "Planned rows are bound explicitly by id after Write, so a planned row does not need the fan-out to get its own decisions"

[[source]]
path = ".implement-v2-runs/postmortem-2026-12/06-planning.md"
line = 383
claim = "Postmortem: task 31's view is 78 KB, with 48 decisions (50 KB), of which 10 are bound by id; it names bind_names as the cause and proposes fixes A and B"

[[source]]
path = ".implement-v2-runs/postmortem-2026-12/07-workers-review.md"
line = 170
claim = "Postmortem: 31 of 84 views went over the Bash output cap and 23 workers skipped the decision bodies; it blames path binds on hub files"
```

## Answer

`worker()` (view.rs:518-528) prints a decision in full when any `binds` entry satisfies `bind_names` (view.rs:651-668). That happens in three ways: (1) a task-id bind equal to the row's id; (2) a path bind that owns, or is owned by, one of the row's files; (3) a task-id bind to *another* task X that shares any file with the row (view.rs:656-661), with no limit by milestone or order.

I re-rendered the views with tomlctl 0.29.0 and they match the postmortem: the private project's task 31 is 78,222 B with 48 decisions, task 20 is 61,161 B with 44, task 5 is 13,284 B with 7. For task 31, 10 decisions come from way (1), 5 from (2) and 33 from (3). Those 33 add 35,278 of its 50,307 decision bytes, and 29 of them arrive only through `capture.ts` (held by 14 rows) from milestone D and E rows. So 07's claim that hub *path* binds cause it is mostly wrong: path binds add 5.

Way (3) is deliberate. The test at plan_view.rs:1148 pins it, and gate-fix.md:75,89 relies on it for fix rows, which are minted after binding and so have no bind of their own. Postmortem 06's Fix A (id and path binds only) would give gate-fix row 35 zero decisions instead of 3, and replan row 36 one instead of 7.

Recommended rule: a task-id bind on X reaches row R through a shared file f only when X is the *latest* row before R holding f, ordered by milestone order and then id (the "last writer" gate-fix.md:75 already names). Print the decisions that way (3) would have reached under today's rule, but no longer does, as one line each under a separate heading: id, class, and the task and file they came through. That index is about 2.6 KB for task 31, against the 35 KB those decisions cost in full today, and it keeps gate-fix.md:89's check and discoverability.

I simulated the rule over every row of the private project (114) and validated the simulation against the real counts for tasks 5, 20 and 31 in the private project and tasks 40, 41, 46 and 73 in v2-run-loop. Decisions printed in full drop from 2628 to 1097 and the per-row maximum from 55 to 38. Task 31 goes to 18, tasks 63 and 64 (one-file `capture.ts` fixes) from 44 to 13 and 4, gate-fix rows 35 and 36 to 3 and 6 (unchanged), and the plan_view.rs:1148 test still passes. A tighter variant, which also requires X to be in R's milestone, gives 698 with a maximum of 20, but it fails that test and drops cross-milestone fix rows.

The code cannot settle whether a given dropped decision was *needed*. The index line is the hedge. The open case is `/apply-v2` rows (milestone `apply-1`), which still reach 33 to 38 because each touches many files with different last writers.

## Findings

- **Library/API or file**: tomlctl/src/plan/view.rs:651 `bind_names` (task-id arm, lines 654-661)
- **Source**: `tomlctl plan view --slug <its-flow> --for worker --task 31` run in the sibling checkout, which printed 78,222 B and 48 `### D` headings. Each decision was then classified against `tomlctl tasks list --select id,files` and `tomlctl items list plan.toml --array decision --select id,binds`
- **Evidence-grade**: high
- **Finding**: The task-id fan-out, not path binds, causes the decision bloat: 33 of task 31's 48 decisions (35 of 50 KB) arrive only because another bound task shares a file, 29 of them through `web/scripts/capture.ts`.
- **Details**: The fan-out compares `normal_path` equality between the bound task's `files` and the row's `files` across all milestones (commit ff54cd7d added it with no stated reason). Task 20: 38 of 44 decisions come from fan-out. Task 5 (milestone A) inherits 7 decisions bound to later B and C rows that edit the same spec file. In dev-tools v2-run-loop the effect is milder: 425 decisions printed across 73 rows, 197 without the fan-out.
- **Counter**: If the private project's `plan.toml` binds had task 31's id on those 33 decisions, they would be direct binds. The listed binds show they do not, for example D37 binds `23 48 25`.
- **Impact on plan / report**: Fix `bind_names`' task arm. Re-scoping path binds at authoring time (07's fix 3) addresses 5 of the 48 decisions at most.

- **Library/API or file**: tomlctl/tests/plan_view.rs:1148 `a_task_bind_reaches_a_row_on_the_bound_tasks_files`; claude/skills/implement-v2-engine/references/gate-fix.md:75,89
- **Source**: the test body (fix row 3 in milestone B holding `src/a.rs` sees D1, bound to task 1 in milestone A) and gate-fix.md:89 ("every decision bound to the row's files, or to a task holding one of them")
- **Evidence-grade**: high
- **Finding**: The fan-out is a documented, tested channel for minted fix rows, so postmortem 06's Fix A and 07's fix 1 (id-bound only) would strip fix rows of their decisions.
- **Details**: Simulated on the private project, id plus path binds alone give gate-fix row 35 zero decisions (3 today) and replan row 36 one (7 today), and they fail the test above. Any rule must keep some fan-out for rows minted after binding. The tighter same-milestone variant also fails this test, because the fixture's fix row and bound task sit in different milestones.
- **Counter**: If every minted row (gate fix, replan, apply) were given explicit binds when minted, the fan-out could go. gate-fix.md:89 adds binds only when a decision is amended, so today they are not.
- **Impact on plan / report**: Narrow the fan-out rather than remove it. This touches tomlctl/src/plan/view.rs `bind_names` and `worker`, tomlctl/tests/plan_view.rs (a new case: an earlier, non-last writer's decision appears only in the index), claude/skills/tomlctl/references/plan.md:419 (spell out the rule), and gate-fix.md:89 (prose "or to a task holding one of them" becomes "the task that last held one of them, others listed by id").

- **Library/API or file**: tomlctl/src/plan/view.rs:518 `worker` (selection) and :651 `bind_names`
- **Source**: an awk simulation in the session scratchpad (view-binding/sim*.awk) over the private project's 114 rows, 90 decisions and 761 row-file pairs, and over v2-run-loop's 73 rows. It reproduces the real view counts exactly for the private project's tasks 5, 20 and 31 and v2-run-loop tasks 40, 41, 46 and 73.
- **Evidence-grade**: medium (simulation of a rule not yet implemented; the base case matches real output exactly)
- **Finding**: Last-writer fan-out plus a one-line index for the rest cuts full-text decisions by 58% while keeping the fix-row channel and the existing test.
- **Details**: The private project's decisions printed in full under each rule (total / per-row max): today 2628/55; id+path only 496; same-milestone fan-out 944/25; last writer within the milestone 698/20; last writer in any milestone 1097/38. Under the last-writer-any-milestone rule, task 31 has 18, task 9 has 20, tasks 63 and 64 have 13 and 4, and gate-fix rows 35 and 36 have 3 and 6. v2-run-loop under the within-milestone variant: 425 to 245. Order for "latest" is the store's checkpoint order, then row id. `apply-1` rows stay at 33 to 38, an open case.
- **Counter**: The cut would be overstated if a dropped decision had been needed by its task, for example D11 (the By-owner page's look, bound to task 20) for task 31, which edits the same page. The index line keeps it one fetch away. Whether workers fetch it is unmeasured: one of 84 workers ran a per-decision fetch, per 07-workers-review.md:186.
- **Impact on plan / report**: Defines the rule: three ways (1-3) in full, with (3) limited to the last writer, and the remaining fan-out as an id index. A `plan check` size warning (07's fix 2) is independent of this rule.

Coverage: read in full tomlctl/src/plan/view.rs, plus claims::owns in tomlctl/src/plan/claims.rs. Read 06-planning.md:383-393 and 463-469, 07-workers-review.md:155-193, the plan_view.rs fixture and the fan-out test, gate-fix.md:75-95, and the binds rows of plan.md, plan-store.md, write-and-prove.md and elaborate.md:127. Checked the fan-out's origin with `git log -S` (ff54cd7d, which gives no reason). Rendered real worker views: the private project's tasks 5, 9, 20, 31 and 63; dev-tools v2-run-loop (all 73), v2-ui-fidelity (all 58) and v2-apply (all 56). Ruled out: path binds on hub files as the main cause (5 of 48 for task 31); postmortem Fix A as stated (breaks fix rows and the test); a hub-file threshold (owners/+page.svelte is held by 11 rows, close to capture.ts's 14, so no threshold separates relevant from irrelevant). Context7 is not applicable, because every claim here is in-repo code or store data.
