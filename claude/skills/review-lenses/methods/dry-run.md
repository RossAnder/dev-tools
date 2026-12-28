+++
id = "dry-run"
status = "stable"
+++

# Dry run

Execute one plan task in your head, holding exactly what its worker will hold, and record every point where the task as written makes the executor guess, overreach or fail. Models judge underspecification poorly by inspecting a plan; they find it reliably by trying to carry a task out.

## Procedure

1. **Hold a worker's context and no more.** Fetch the task with `tomlctl plan view --slug <slug> --for worker --task <id>`, the view a worker's dispatch reads. It prints the brief's Intent and Non-goals, the decisions binding the task and those reaching it through earlier work, the contracts naming it, the task itself (action, detail, files, outcome, constraints, accept checks, premises and means), the design sections its spec cites and the handovers the plan holds. Do not read other tasks, decisions or contracts the view leaves out, design sections the spec does not cite, or anything under `docs/flows/<slug>/notes/`, unless the task's detail names it. A task that only works with context its worker does not get is the finding. Comparing the task with the milestone's others, for a file both edit or for what the bound lens asks, comes only after the dry run of the task is written down, and never fills a gap the dry run found.
2. **Walk the task in order.** Take the action, then each sentence of the detail and each means, and for each step work out what you would do next: which file you would open, what you would write, which command you would run. Read the code the step reads. Do not edit anything and do not build.
3. **Record four kinds of fault as you go.**
   - **Decisions left to the executor.** Anything you would have to decide that neither the task nor the rest of the view settles: a name, a signature, a field or enum value, an error shape, an ordering, a default, a choice between two readings of a sentence. Write down both readings when the text has two. A decision a binding decision, contract or cited design section settles is not one.
   - **Files touched against `files`.** List every file the work would create, edit or delete, then compare that list with the task's `files`. A file the work needs that the list omits, a listed file the work never touches, a `(new)` file that already exists and a file another task of the same milestone also edits with no `needs` path between the two are each a fault. Count the call sites, imports and tests a signature change drags in; they are where the list usually falls short.
   - **Accept checks not runnable as written.** Read each accept check as the executor will type it: a path that will not exist after the task, a flag the tool does not take, a test name the task does not create, a `forward` check that already passes today, a `falsifier` that cannot fail, a check its `Run by` owner cannot run. Run a command only when it is cheap and read-only; judge one that builds, runs a suite or writes by reading it.
   - **Unconfirmed premises.** Every claim the task makes about current behaviour — its `premises` entries, and any in its action, detail or means: a function's signature, a file's location, a type's fields, what a command prints, which caller exists — that you check and find false or cannot find. Cite the `file:line` you read. A premise you confirmed is counted in the coverage note, not a finding.
4. **Check the size.** A task whose dry run spans clearly more than its `effort`, or that could not land in one focused session, is a sizing fault; name the split.
5. **Classify each fault.** Class it by its effect, not by how small the edit is. A task that fails, lands wrong or cannot be executed as written is a `defect`, at the severity the bound lens gives it. That covers a step the executor could only complete by inventing a load-bearing decision, a needed file missing from `files`, and an accept check that fails or cannot run because of a wrong flag or path. A fault the task still lands right with, such as a listed file the work never touches or a stale citation, is a `cleanup`. A sequencing or scope question that needs someone to decide is `advisory`. Target each row at the record the fix edits, with `target`, `expect` and `new` as `review-method/references/plan-records.md` sets out; `plan view` leaves out stored accept fields, so copy an `expect` from `tomlctl tasks show <ref> --slug <slug> --with spec`.

## Coverage

The coverage note counts the tasks dry-run, the files read, the premises confirmed and the accept checks run or judged by reading. A candidate fault you cleared goes in the rule-out file with its reason.
