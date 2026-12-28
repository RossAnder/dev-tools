+++
id = "plan-dependencies"
status = "stable"
families = ["plan"]
mode = "judgement"
produces = ["defect", "cleanup", "advisory"]
owns = ["missing-edges", "edge-correctness", "checkpoint-coherence"]
activation = "floor"
slice = "whole-scope"
+++

# plan-dependencies

## Question

Does the task graph carry every ordering the work actually needs, does each `needs` edge point the way the data flows, and is each milestone a coherent increment that builds and passes its gates on its own?

## Owns

`missing-edges` — a task that consumes what another task builds, or edits a file another task also edits where the order of the two edits matters, with no path between the two through `needs`, `coupling` or an `after:` premise. The run starts a task once its `needs` are done and its files are disjoint from every running task's, so two tasks with no path run in either order; a pair the prose orders but the graph does not is still a missing edge.

`edge-correctness` — a stated `needs` or `coupling` edge that is the wrong edge: it names the wrong task, runs against the data flow, or orders two tasks that need no order and so serialises work for nothing.

`checkpoint-coherence` — a milestone that is not a buildable, logically coherent increment: one whose gates would fail at its commit because work it relies on lands in a later milestone, a row whose `needs` reach a row of a later milestone, or a milestone order that the work requires and no `needs`, `coupling` or `after` link enforces.

## Probes — plan

The milestone is the commit unit: each milestone's rows run, its `gates` run once every row is done, and the milestone is committed as one. Each row's `milestone` names its milestone, and a milestone's `after` names one that must be committed before it starts. Read the graph with `tomlctl tasks list --slug <slug> --select id,ref,milestone,needs,coupling,files --lines`, and a row's premises with `tomlctl tasks show <ref> --slug <slug> --with spec`.

Start from the `STORE CHECK` fence in `pack.md`. Its `plan check:` and `tasks check:` sections carry the store's invariant checks over the edges as written: cycles, dangling and duplicate references, same-file pairs with no path, rows that need a row of a later milestone, symbols one task introduces that an unlinked task names, a milestone `after` that names an unknown or later milestone, milestones whose order nothing enforces, and rows that need an external gate effect inside their own milestone. Read those classes as ground truth for the edges the plan states, and do not re-derive them. Turn each error-class entry into a defect, citing the class and the task ids. A clean fence is evidence about the edges present, never that none is missing, so spend the cell on what a graph check cannot see. When the fence is absent it says why; walk the graph and the milestones by hand and say so in the coverage note.

- Data flow: for each task, list what it consumes — a type, a function, a file, a table, a flag, a fixture, a command another task adds — and find the task that produces it. A producer with no path to its consumer is a missing edge. The store's symbol heuristic reads only names a row's action introduces; a dependency carried by behaviour, a schema or a generated artifact is invisible to it.
- Shared files: tasks whose `files` intersect, or whose action, detail or means edit the same file, with no path between them, including pairs the fence did not report because one side leaves the file out of its `files`. Two such tasks never run at once, but they run in either order; a pair is a missing edge only when one edit depends on the other.
- Edge direction and necessity: for each stated edge, name what flows along it. An edge with nothing flowing is unneeded serialisation; an edge whose producer is actually the consumer is reversed; an edge naming a sibling task instead of the one that builds the artifact is misdirected. An `after:<id>` premise orders its row behind task `<id>` as a `needs` edge does; judge it the same way.
- Milestone boundaries: judge broken-state hazards at milestone commits, not between tasks. For each milestone, ask whether its gates would pass and the tree would build if the run stopped right after its commit: a type added in one milestone and first used in a later one is fine; a caller changed in one milestone and its callee in a later one is not.
- Milestone order: for each milestone that must follow another, find the `needs`, `coupling` or `after` link that forces it. A later milestone that reads what an earlier one builds and has no such link can run first.

## Does not flag

- Confirmations: an edge or milestone that holds is counted in the coverage note, never a row.
- Anything the fence reports, restated as a judgement of your own; cite the fence entry once and add only what it cannot know.
- Transient breakage inside one milestone; the tree is not required to build between the tasks of a milestone, only at its commit.
- How the work is split into milestones, which is a design decision, and a milestone's `goal` and `gates` as fields. Whether a risky task such as a migration or a public-API change ends its milestone is plan-risk's.
- An edge the plan documents as deliberate, such as an ordering kept for review convenience; raise it as `advisory` with `angle = challenge` if it costs real parallelism.
- Speculative orderings with no named artifact flowing between the tasks.
- Tasks or files outside the plan, and edge rewrites whose parallelism gain is negligible against the risk of reordering.

## Edit forms

Each fix targets a record, as `review-method/references/plan-records.md` sets out: `target`, with `expect` the field's current value and `new` its replacement.

- `add` — a missing dependency added to the consuming task's `needs`, `target = "task:<ref>.needs"`, with `expect` and `new` the whole list of task ids, naming in `edit` what flows along the new edge.
- `change` — a misdirected or reversed edge corrected on the task's `needs`, or a task moved to the milestone where it closes a coherent increment, `target = "task:<ref>.milestone"`.
- `remove` — an edge with nothing flowing along it, dropped from the task's `needs`, when removing it changes no other task's reach in a way the plan relies on.

A milestone order fault whose fix is an `after` link has no record target; raise it as `advisory`, naming the two milestones.

## Advisory angles

- `alternative` — a regrouping of tasks into milestones that would give coherent increments with more parallelism, when it reshapes the plan beyond single-edge edits.
- `challenge` — a documented ordering or grouping decision the graph argues against; name the decision in `challenges`.

## Severity calibration

- `critical` — an error-class entry in the store check (a cycle, a dangling or duplicate reference, a row needing a row of a later milestone), or a missing edge that lets a consumer run before the task that builds what it needs, so the run fails as scheduled.
- `major` — a same-file pair whose order matters and has no path, a reversed edge, or a milestone whose commit leaves the tree unbuildable or its gates failing.
- `minor` — an unneeded edge that only costs parallelism, or a milestone order that holds today only by store order.
