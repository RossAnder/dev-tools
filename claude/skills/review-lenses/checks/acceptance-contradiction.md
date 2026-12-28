+++
id = "acceptance-contradiction"
status = "stable"
families = ["plan"]
executor = "cell"
produces = ["defect"]
activation = "floor"
+++

# Acceptance contradiction

## Runs

A cross-task scan of the flow the assignment names for accept entries that another task makes unsatisfiable. A cell partitioned to one task cannot see a contradiction spanning two, so this check runs over the whole plan inside the `plan-checks` cell, beside `two-control-probe` and `falsifiability`. It runs nothing but Read, Grep and read-only commands. Load `review-method/references/plan-records.md` for the finding shape.

1. **List what each entry presumes.** Read every task's `spec.accept` entries (`check` and `positive`) and `spec.constraints` with `tomlctl tasks show <id> --slug <slug> --with spec`, plus each contract's `claim` and `check` in `plan.toml` and `brief#Success criteria`. For each, write down the state it needs to hold when it is checked: a file, section, symbol, test name, store row, string or count. A count presumes every other source of the counted text stays put.
2. **List what each task removes or changes.** From each task's `files`, `action`, `detail` and `spec.means`, and the contracts' `provides` and `consumes`: files deleted, symbols, tests and sections renamed or removed, rows a migration drops, strings rewritten, and occurrences added to or removed from a file another entry counts.
3. **Pair them.** For each presumed state, find every other task that removes or changes it. Place each pair on the dependency graph, whose edges are each task's `needs`, read with `tomlctl tasks edges --slug <slug>`: the remover upstream of the presumer, the presumer upstream of the remover, or the two unordered. Contracts that list several `tasks` are the other source of a shared state.
4. **Check the end state.** A success criterion, a `guard` entry and a contract's `check` hold after every task has landed, so the state they presume must survive every task, whatever the order.

## Interpreting the result

A pair is a contradiction when no execution order satisfies both: the remover is upstream of the presumer; the presumed state is checked at the end and some task removes it; or two tasks each presume state the other removes. A pair whose two tasks are unordered, so one of the two possible orders fails, is a contradiction the scheduler may or may not trip; the edge that settles it puts the presumer first.

Not a contradiction:

- the presumer is upstream of the remover and its entry is checked only when the presumer lands, never re-checked at the end;
- the remover's own entry asserts the removal, and the presumer is a `falsifier` describing the tree before it;
- the remover restores the state in a form the entry still matches, such as a rename the entry's pattern also matches.

Two tasks whose intents conflict, rather than their accept entries, are feasibility's coherence concern; a dependency edge missing for any reason other than an entry's presumed state is plan-dependencies'.

## Fence or finding mapping

This check writes findings, no fence. Every row has `lens = "check:acceptance-contradiction"` and targets the presuming record: `task:<ref>.spec.accept[<n>]`, `contract:C<n>.check` or `brief#Success criteria`, with `file` the record's file and `symbol` the task ref or record id as `plan-records.md` gives them. `expect` is the whole presuming entry and `new` the rewrite when one entry settles it; an edge fix targets `task:<ref>.needs` the same way, with the whole `needs` list in `expect` and `new`. `failure_scenario` and `evidence` name both tasks, the presumed state and the record of the other task that removes it. Never put a `proof` on a finding of this check.

- **No order satisfies both** — `critical` defect: it is unresolvable at runtime and costs a repair task. `fix` rewrites the presuming entry to assert state that survives, or the remover to preserve it.
- **Unordered pair** — `major` defect: one scheduling order fails. `fix` adds the edge that puts the presumer first, or rewrites the entry so neither order fails.

A defect that one entry or edge rewrite settles carries no `blocked_on`; one where both tasks genuinely need the contested state carries `blocked_on = "design"`, naming what is missing in `blocked_missing` and the change to the two tasks' contract in `blocked_contract`. The coverage note counts the pairs examined. A pair you cleared goes in the rule-out file with its reason.
