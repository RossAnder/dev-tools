+++
id = "falsifiability"
status = "stable"
families = ["plan"]
executor = "cell"
produces = ["defect", "cleanup"]
activation = "floor"
+++

# Falsifiability

## Runs

A static sweep of every accept entry of the flow the assignment names, and the precondition judgement behind every predicted break. It runs inside the whole-plan `plan-checks` cell beside `two-control-probe` and `acceptance-contradiction`, reads records only and builds nothing. Load `review-method/references/plan-records.md` for the finding shape.

Read each task's `spec.accept` entries with `tomlctl tasks show <id> --slug <slug> --with spec`. For each entry, `kind` gives the polarity (`forward`, `falsifier` or `guard`), `check` the command and `positive` the control input a correct implementation produces. Success criteria are `brief#Success criteria`; each milestone's gates are listed by `tomlctl plan emit gate-list --slug <slug> --milestone <id>`, which with no `--run-dir` writes nothing.

1. **Name the failing input.** For each entry and each success criterion, name the input that makes it fail: the tree, file content or test outcome under which it reports failure. Then name the wrong implementation — a no-op, a partial edit, an edit to the wrong file — and ask whether the entry still passes on it. An entry that passes for the wrong implementation as readily as for the right one does not discriminate. Judge a `falsifier` or `guard` entry under its own polarity. An empty `positive` on a forward entry means no correct input was named; say so.
2. **Hunt the vacuous shapes** in each `check`. Each reads as a real check on the page:
   - both sides of a comparison `undefined`, null or empty, so equality holds trivially;
   - an optional key or field the type system never requires, so adding it produces no error anywhere and a "compiles" check proves nothing;
   - an empty match set: a `for` loop, `find` or glob over paths that match nothing, so the body never runs and the command exits 0;
   - a path filter matching nothing (`git diff -- <path>`, `rg <pat> <dir>`, a test filter naming no test) that exits 0 on empty output;
   - a count or existence check satisfied by text a record, a fixture or an unrelated file already contains;
   - "test X passes" where X asserts nothing the task changes, or asserts only an ordering both the old and the new values satisfy.
3. **Judge the break preconditions.** For every entry, criterion or milestone gate predicting what a compiler, type-checker, linter or test runner will report ("errors only in these four files", "goes red until task N", "clippy reports nothing in X"), find the milestone gate that runs that tool, then check statically, from the config and the code:
   - each file the prediction names is inside the tool's reach: a `tsconfig.json` `include`, `exclude` or `files`; a crate member or target the command builds; an ESLint ignore pattern; a project the `dotnet` command loads;
   - the rule that would fire is enabled: `noUnusedLocals` and `noUnusedParameters` are off unless set; a clippy lint outside the default groups fires only when a `[lints]` table, `clippy.toml` or crate attribute enables it; an `#[allow]` on the module silences it;
   - the construct produces a diagnostic at all: `dead_code` does not fire on a `pub` item of a library crate; a doc-comment reference is not a use; adding an optional key requires nothing of any call site; `cargo clippy` without `--all-targets` never sees test code;
   - the milestone's gates run the tool over what the prediction names, with the flags the prediction presumes.

   No baseline run backs this step, so the coverage note counts these predictions as judged statically.

## Interpreting the result

An entry passes this check when you can name both a failing input that a missing or wrong implementation produces and a passing input a correct one produces. Where one of the two cannot be named, the entry is vacuous for that reason; quote the shape from step 2 it falls under.

A break prediction passes when every precondition holds. **Never compare the tool's output today against the prediction.** A prediction describes the tree after its task lands, which does not exist yet; that comparison would fire on every forward-looking prediction in every correct plan.

The gate proves a named test from the suite's results and fails an accept entry whose selection matches no passed test. So the fix for a check that can pass with no test run is a selection narrow enough to name the test, never a pipe into `grep` and never a second command for the same test.

Defer to `two-control-probe` where a probe ran: an entry whose stored verdict observed both controls takes its verdict from that probe, and this check adds a row only for a shape the two controls cannot see, such as a wrong implementation that would also pass.

## Fence or finding mapping

This check writes findings, no fence. Every row has `lens = "check:falsifiability"`, `target` the record the finding is about — `task:<ref>.spec.accept[<n>]` for an entry, `brief#Success criteria` for a criterion, `milestone:<id>.gates` for a gate — with `file` and `symbol` as `plan-records.md` gives them for that target. `expect` is the entry, quoted text or gate list as it stands, and `new` the replacement. Never put a `proof` on a finding of this check; its fixes tier cited or advisory.

- **Failed break precondition** — `critical` defect: an over-predicted break silently removes a later task's only signal, and an under-predicted one sends an agent chasing another task's breakage. `evidence` cites the config or code line that fails the precondition; `fix` says whether to correct the prediction, the command or the config.
- **Vacuous entry** — a defect. `critical` when no other entry on the same task, or criterion on the same goal, discriminates, so the task can land a no-op green; `major` when a discriminating companion exists and the vacuous entry only adds false confidence. `failure_scenario` names the wrong implementation that passes; `fix` and `new` give an entry that fails on it.
- **Missing perturbation** — a "test X passes" entry whose test does bind the change, on a task with no `falsifier` entry naming the perturbation that turns X red, is a `cleanup` appending that entry at `task:<ref>.spec.accept[+]`.

A defect whose replacement entry is known carries no `blocked_on`; one where no existing test or command can bind the change and one must be designed carries `blocked_on = "design"`, naming the unbound change in `blocked_missing` and the test or command the plan must gain in `blocked_contract`. The coverage note counts the entries swept and the break predictions judged. A shape or prediction you suspected and cleared goes in the rule-out file with its reason.
