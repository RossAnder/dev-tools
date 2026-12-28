+++
id = "plan-executor"
status = "stable"
families = ["plan"]
mode = "executor"
produces = ["defect", "cleanup", "advisory"]
owns = ["executor-decisions", "files-parity", "runnable-acceptance", "task-sizing"]
activation = "floor"
slice = "per-task"
methods = ["dry-run"]
+++

# plan-executor

## Question

Holding only what its implementer will hold, can each task in this slice be carried out as written, without guessing a decision, touching a file its `files` omits, or meeting an accept check that cannot run or cannot fail?

## Owns

`executor-decisions` — a choice the task leaves to whoever executes it that the task, its spec and the decisions, contracts and design sections bound to it do not settle: a name, a signature, a field or enum value, an error shape, an ordering, a default, an architectural placement, or a sentence with two readings that lead to different code, or where a capability lives that another task of the milestone needs too, when no earlier task builds it.

`files-parity` — a mismatch between the files the task's work creates, edits or deletes and its `files`: an edit target the action, detail or accept checks name that `files` omits, a listed file the work never touches, a file marked new that already exists, or a file a task with no dependency path to this one also edits.

`runnable-acceptance` — an accept check that cannot run as the executor will type it, or cannot fail: a path that will not exist after the task, a flag the tool does not take, a test name the task does not create, a `forward` check that already passes today, a `falsifier` that does not hold on the current tree, or the lack of any entry that fails while the symbol or file a replacing task retires is still there.

`task-sizing` — a task whose dry run spans clearly more than its effort tag, that could not land in one focused session, or whose file count is far beyond what one focused session can hold without the parts being inseparable.

## Probes — plan

Run the `dry-run` method once per task in the slice, from the context an implementer's dispatch carries: what `tomlctl plan view --slug <slug> --for worker --task <id>` prints for the task, which holds its intent, the decisions, contracts and design sections bound to it, and its spec. Read the code each step would read; never edit and never build.

- Walk the action, then every sentence of the detail and the spec, and say what you would do next: the file you would open, what you would write, the command you would run. A step where you would have to pick between alternatives the text does not choose between is an executor decision; quote both readings.
- A decision counts only when it is load-bearing: a different choice would change behaviour, an interface another task consumes, or what the accept checks test. A local variable name is not one.
- Build the list of files the work touches from the dry run, not from the task's prose: count the call sites, imports, re-exports, tests and fixtures a signature or schema change drags in. Compare that list with the task's `files`, both ways. A test file an accept check names and `files` omits is the classic omission, and it matters because the scheduler, the task check and the milestone commit all trust `files` verbatim, and a worker may not edit a file outside it.
- For each file the task touches, check whether a task with no dependency path to this one also lists it; parallel scheduling would collide there.
- Read each accept check as the executor will type it. Run it only when it is cheap and read-only; judge one that builds, runs a suite or writes by reading it. Read its recorded probe verdict from `tomlctl tasks show <ref> --slug <slug> --with spec`, and check its `kind`: a `forward` check that already holds today is vacuous unless it is a `guard` beside a discriminating entry, and a `falsifier` must hold on the current tree.
- An "X passes" accept check carries an implicit falsifier: name the change to the code that would make it fail, and check the named test would actually bind it.
- Every claim the task makes about current code that the step depends on — a signature, a file's location, a type's fields, what a command prints, which caller exists — is checked at its `file:line` before the step is judged. A false premise that breaks the step is a finding here; a confirmed one is counted in the coverage note.
- A task that only works with context its implementer does not receive — what `plan view --for worker` withholds: another task's row or spec, the planner's notes under `docs/flows/<slug>/notes/`, a decision, contract or design section not bound to the task — when its detail does not name that record or file.
- Size: compare the dry run's breadth with the effort tag and with what one worker can carry in one session. Name the split when you flag one: which files and which steps go in each part.
- Two or more tasks of one milestone that each need the same capability, such as the same helper, parser or lookup, with no earlier task that builds it for the others to need: each will write its own. The worker view shows one task, so list the milestone's others with `tomlctl tasks list --slug <slug> --where milestone=<id> --select id,title,files --lines`, and open the ones that could need the same thing with `tomlctl tasks show <n> --slug <slug> --with spec`, whether or not they are in the slice, at the point step 1 of the `dry-run` method allows it. It is an executor decision, filed on the later task, naming the others.
- A task whose outcome replaces existing behaviour with no accept entry that fails while the replaced symbol or file is still there: the old path will stand beside the new one.

## Does not flag

- Confirmations: a task that dry-runs clean, a premise that holds and an accept check that probes healthy are counted in the coverage note, never rows.
- Decisions the records bound to the task settle — its decisions, contracts and design sections — even when the task does not restate them; the implementer receives them in its view.
- Implementation detail any competent executor resolves the same way from the surrounding code's idiom; a decision is a finding only when two reasonable executors would diverge on something that matters.
- Whole-plan concerns: missing or wrong dependency edges and milestone coherence (plan-dependencies), goal coverage, plan-wide alignment, enumeration drift and unmentioned consumers (plan-grounding), and cross-task accept-check contradictions or the whole-plan two-control sweep (the plan-checks cell). A single task's own `files` and accept checks stay here, and so does a capability two tasks of one milestone would each build.
- Line-number drift in a citation the task does not depend on to act; that is plan-grounding's alignment sweep.
- A task's design choice the plan records as deliberate; raise it as advisory with `angle = challenge` if it still seems wrong.
- Speculative failures with no step of the dry run that produces them, and style-only preferences about how a task is worded.
- Effort tags that are off by one step but still land in one session.
- Tasks outside the cell's slice, read only to compare them with one inside it, and anything the `STORE CHECK` fence already reports.

## Edit forms

Edits name a record in `target`, with its current value in `expect` and the replacement in `new`, as the plan-records reference sets out; copy `expect` from `tasks show`, never from `plan view`.

- `change` — add the missing file to the task's `files`, `task:<ref>.files` (and to its action, `task:<ref>.action`, when the action should name it), drop a listed file the work never touches, fix a path, flag or test name in an accept check, `task:<ref>.spec.accept[<n>]`, or correct its `kind`.
- `change` — settle an executor decision when the records bound to the task or the code already imply the answer: write the chosen name, signature or value into `task:<ref>.detail`.
- `add` — a `falsifier` or a discriminating `forward` entry beside a vacuous one, `task:<ref>.spec.accept[+]`.

A decision the plan has not made and that needs its author is a defect with `blocked_on = "decision"`, naming the open choice in `blocked_missing` and at least two options in `blocked_options`, each with its consequence, or advisory when the task still executes either way.

## Advisory angles

- `direction` — a split, merge or reordering of tasks the dry run suggests, when the plan's author has to weigh it against the dependency graph.
- `risk` — a step that executes as written but depends on an environmental fact the dry run cannot confirm, such as a tool version on the executor's machine.

## Severity calibration

- `critical` — the task cannot be executed as written: an accept check no correct implementation can pass, a step that fails on a false premise, or a load-bearing decision with no basis in the plan or the code. So is an accept check that cannot fail when no other entry on the task discriminates, by the Vacuous entry rule of [`falsifiability`](../checks/falsifiability.md#fence-or-finding-mapping).
- `major` — the task executes but lands wrong or unsafely: a file missing from the task's `files`, an accept check that cannot fail beside one that discriminates, a decision two executors would resolve differently in a way another task depends on.
- `minor` — friction that a careful executor works around: a sizing overrun inside one session, a stale flag spelling in the action or detail with an obvious correction, a decision with one sensible answer the text forgot to state.
