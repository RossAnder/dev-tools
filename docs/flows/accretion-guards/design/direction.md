# Direction

## Overarching

**The direction.** `tomlctl` enforces what a success criterion needs enforced, and nothing more:
the warning for a code task that names no precedent, the duplication lens a flow-bound review may
not drop without a waiver, the line measure behind the test signals, and the owner entries printed
in each worker's task view. A project's owner record is a store under `.claude/` that only
`tomlctl` writes; it appends an owner itself when a duplication fix is reconciled, and when the
commit is stamped of a task that declares the owner it built or settled on. Every other rule
lands as text in the skill, lens or reference that already owns its subject.

**What it optimises for.** That the guards hold without anyone remembering them: a dropped lens
costs a waiver, a missing precedent prints a warning, an owner settled by a fix is recorded by the
tool. And that the harness ends lighter in its repeated parts than it began: one pre-flight owner
in place of seven capability lists and three pre-flight shapes, one text for each helper the
Workflow scripts share, and a root CLAUDE.md that points at owners instead of restating them.

**What it gives up.** Hand curation as the record's main path: entries are composed from what a
finding or a task already states, the concern in a short phrase of its own, so a poorly named
concern yields a poor entry. And enforcement of the
rules that stay prose: the foundation-task rule and the retirement rule are checked by the plan's
review and by accept checks, not by a refusal.

**What every task must stay consistent with.**

- Extend a named owner. Each rule, field, check or step has one owning file, and a task that adds
  one says which file that is. No task adds a second home for a fact another file states.
- Reuse what the stores already carry before adding to them: the task spec's `precedent`, an accept
  entry the gate runs, the catalogue's `apply_when`, the gate-fix row shape, the shared-block
  verifier, `plan emit launch-args`.
- Add no new agent kind, saved Workflow or review mode, and no verb group but `owners` (D5). The new parts are the `owners` group with its module, and the
  `flow-preflight` skill, which replaces more than it adds.
- State the weight. Each milestone's section below names what it adds to the harness, in parts and
  in lines, and what it removes.
- Describe a driven project by its stack, never by its name or path: this repository is public.
- A label names its id first and then its subject in plain words; a running Workflow announces the
  harness stage and its step as its opening phase title, which pi shows as the run's name, and
  never the flow's name.

## Milestone A

**What it contributes.** Everything `tomlctl` must know before the harness text can lean on it:
the owner store and its three verbs, owner entries in the worker view, the append when a
duplication fix is reconciled or a task that declares an owner has its commit stamped, the `plan/spec-no-precedent` warning, the `flow_at` catalogue key,
the flow base a finder is given, the test line measure, and task titles and file conflicts in
`plan emit launch-args`. Its external gate installs the binary, so milestone B's text never names a
verb, key or flag the installed binary lacks. Every change here only adds: a binary installed from
this milestone alone behaves as before for a harness that does not yet use the additions.

**How its tasks should read the direction.** Each task extends the module that already does the
nearest thing and says so in its precedent: `generated.rs` for a glob-keyed project file and its
view lines, `inputs.rs` for a top-level store, `claims.rs` for path ownership, the existing
`apply_when` keys, the existing `Threshold`. A reference row or a class row lands with the code it
documents, because the dispatch tests hold the two together. Nothing here changes what an existing
verb prints except by adding keys.

**Weight.** Adds one module and one small verb group (`owners add`, `remove`, `list`), eight
extensions of existing code (tasks 3 to 9 and the owner append at a commit stamp), one reference
file and eight capability names; about 1,700 lines of Rust with their tests and about 170 lines of
reference text. Removes nothing.

## Milestone B

**What it contributes.** The harness text, scripts and runtime that use milestone A: the plan
rules for precedent, a shared capability's one owner, and retirements; the lens and catalogue
entries; the duplicate check before a milestone's gate; the one pre-flight skill; the Workflow
scripts' shared helpers, labels and stage names; pi's run line; and a root CLAUDE.md that points
at owners. The duplicate-check step of `plan next` lands here and not in milestone A, beside the
engine text that runs it, so no installed binary names a step the engine cannot yet perform. Its gate installs the binary and links the skills outside the repository, which a revert of its commit does not undo: after such a revert, run `cargo xtask install tomlctl` and `bash scripts/link-claude.sh` from the reverted tree before the next /implement. The same two commands, run from the working tree, are needed before any flow command starts in a new session between the carrier edits (task 13) and that gate: the linked carriers then already name a skill and a capability that only the gate links and installs.

**How its tasks should read the direction.** A rule goes into the one file that already owns its
subject, in that file's own voice and at its own level of detail, and replaces what it supersedes
in the same edit. A task that moves a fact deletes the old copy and proves it gone. Text is written
for the agent that will read it cold: it states what to do and where to look, never the history of
this flow.

**Weight.** Adds one skill (`flow-preflight`, about 90 lines), one engine reference (the duplicate
check, about 70 lines) and about 80 lines of rules and probes in existing files. In code it adds the `duplicates` step
of `plan next` with its capability name and tests (Rust, about 250 lines), a label helper and
the shared helper blocks across the six Workflow scripts with a test loader module (JavaScript,
about 150 lines, much of it marker lines and moved test code), and the stage title on pi's run
line with its test (TypeScript, about 100 lines). Removes seven
hand-kept capability lists and three pre-flight shapes, the assertion that kept two lists in step, the
Workflow script's own copy of the ownership rule, the compose reference's prose rule for
intent-fidelity, and about 1,700 words of the root CLAUDE.md.
