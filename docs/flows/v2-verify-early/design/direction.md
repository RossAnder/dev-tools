# Direction

## Overarching

The worker checks itself, with a backstop before the gate. A trivial failure is caught where the work is
done: when a task finishes, one tool call runs the format and lint forms of the milestone's gates over
the task's own files and the tests the task wrote or changed, and the tool, not the worker, records what
passed. Whatever a worker could not run is rerun in a short tier before the gate. The gate then runs
cheap commands first and each suite once, proves every test an accept check names from the suite's own
results, settles a flake by a narrow rerun, and is run by a deterministic runner the orchestrator
launches.

It optimises for the first gate round passing unless behaviour is wrong, and for a gate that costs about
what its commands cost. It gives up the simplicity of a worker that runs nothing: on a stack whose
runner shares a build lock, a worker's narrow test compiles its siblings' unfinished edits, so a failure
that names only other rows' files is classed as noise and left to the tier before the gate.

Every task stays consistent with these:

- **One home for runner knowledge.** What the tooling knows about a test runner or a format or lint
  tool (how to recognise its command, its narrow and rerun forms, whether it stops early, how to read
  ids from its output) lives in `tomlctl/src/gate/runner/` and nowhere else. A task that needs such a
  fact calls that module; it never adds a second parser, pattern or per-runner branch elsewhere.
- **Derived, not marked.** Coverage, tier and rerun form are worked out from a command's text and the
  project's `.claude/gates.toml`, so a plan written before this work benefits as it stands. No task adds
  a field a planner must remember to set for the common case.
- **Unrecognised means unchanged.** A command the runner module cannot recognise or translate keeps
  today's behaviour: it stays a command in the list and runs. Nothing is skipped on a guess.
- **Proof is never dropped.** A named test is counted as accepted only when a passed id in a suite's
  results matches it. A narrowed check with no matching passed id is a failure of that accept entry. A
  `covered` check the module cannot translate is trusted as it is today, and the plan check names it.
- **Stack neutral, both platforms.** Rust with cargo and nextest, bun and vitest, pytest and dotnet are
  all served; nothing assumes this repository's commands. Linux and Windows both work, with no file
  symlink on Windows.
- **Additive stores.** New keys in `tasks.toml`, `plan.toml` and gate records are optional and absent
  means today's behaviour, so stores written by the installed binary still load. glimpse links tomlctl
  as a library and must keep compiling.
- **Execution stays in the gate group's run directories.** tomlctl executes only script files in the run
  directory a call is given, written from the approved plan's stored checks and from the `files`, `fix`, `rerun` and `extra_args` forms of the project's `.claude/gates.toml`, a file under `.claude/` changed only by the user or by a writes item the orchestrator reviewed and granted, and read as last committed by a milestone that changes it. No verb executes a string
  from anywhere else.
- **The v1 carriers keep working.** The `verification` agent keeps its loop for them; what it prints and
  returns does not change.

## Milestone A

The foundation and everything that needs nothing from it. The runner module and its adapters land here,
with the project config that overrides them and the two small verbs that let the `verification` agent
call the module in place of its own shell. Beside them run the fixes that stand alone: the base tree,
the refused write, the worker view's decisions, the plan checks that read a milestone's gates, and the
audit. A task here reads the direction above as: build the one home, or stay out of its way.

## Milestone B

The gate and the per-task check, built on milestone A's module. The gate list turns narrowed checks into
proofs and orders its tiers; the record evaluates the proofs; the list runner executes a run directory;
`plan task-check` gives a worker its one call; the tier before the gate picks up what is still not
passed. A task here calls `gate::runner` for every runner fact and keeps every new output key optional.
The milestone ends by installing the binary the next milestone's text names.

## Milestone C

The harness text: the workers' rules, the engines' gate procedure, the planner's rules and the review
checks that shape accept entries. Every row edits prose that a running session reads, so the milestone
runs after the install and under the implement engine's self-edit rule. A task here states the new
procedure once, in the file that owns it, and names only verbs and flags milestone B installed.
