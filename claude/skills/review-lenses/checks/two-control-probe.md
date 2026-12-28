+++
id = "two-control-probe"
status = "stable"
families = ["plan"]
executor = "cell"
produces = ["defect", "cleanup", "advisory"]
activation = "floor"
+++

# Two-control probe

## Runs

Every accept entry of the flow the assignment names, judged by its recorded probe. Static reading endorses broken acceptance commands, because their defects are tool semantics that read as correct on the page, so each entry is run twice before approval: once against the current tree (the negative control) and once against its `positive`, the input a correct implementation produces (the positive control). `tomlctl plan probes` ran both and stored the verdict on the entry, so this check reads those verdicts and never writes a batch or runs a control itself. It runs inside the whole-plan `plan-checks` cell beside `falsifiability` and `acceptance-contradiction`. Load `review-method/references/plan-records.md` for the finding shape.

1. **Read the verdicts.** Run `tomlctl plan check --slug <slug>` and take its `plan/probe-unhealthy` and `plan/probe-absent` findings. Read each entry's stored verdict and fields with `tomlctl tasks show <id> --slug <slug> --with spec`.
2. **Probe-unhealthy.** Raise a `defect` targeting `task:<ref>.spec.accept[<n>]` with `proof {"kind": "probe"}`, `expect` the whole entry and `new` the corrected entry, both with `probe` left out. `new` may change only `check` and `positive`. The severity follows the verdict, by the mapping below.
3. **Probe-absent.** An entry with no stored verdict proves nothing, so raise the finding with no `proof`. It tiers cited when a verifier's citation qualifies and advisory otherwise.
4. **Entries with `writes_build = true`.** They were never probed, since a probe never builds, runs a test suite or writes the tree. Judge each by reading its `check` and `positive` under its `kind`, with the verdict table and pitfalls below, and raise findings with no `proof`. A `check` that delegates to a test is judged by reading the named test: its positive control is a read of the test's assertions against the values the task changes.
5. **Success criteria and gates.** `brief#Success criteria` and `milestone:<id>.gates` map as in `plan-records.md`; compare them with the recorded entries instead of probing them.

## Interpreting the result

An entry's `kind` is its polarity. A `forward` entry describes the tree after the task lands, a `falsifier` the tree before it ("fails on the old values", "goes red until task N"), and a `guard` a state the task must keep. The verdicts invert between them: a forward entry must fail its negative control, a falsifier must pass it. Reading a falsifier with forward polarity is how a permanently green acceptance is certified healthy. Treat any "test X passes" entry as carrying an implicit falsifier: name the perturbation that turns X red.

The verdicts `plan probes` stores, and the ones step 4 reaches by reading:

| `kind` | negative control (`check` today) | positive control | verdict |
| --- | --- | --- | --- |
| forward | fails | passes, or no `positive` | **healthy** |
| forward | passes | — | **vacuous**: it tests nothing, or its premise is false |
| forward | fails | fails | **unsatisfiable**: no correct implementation can pass it; fix the command, never the task |
| falsifier | passes | — | **healthy**: the check binds what the task changes |
| falsifier | fails | — | **permanently-green**: the check cannot see this task's change |
| guard | passes, beside a discriminating entry | — | **healthy** |
| guard | passes, with no discriminating entry | — | **guard-alone**: it cannot tell success from a no-op |
| guard | fails | — | **broken** |
| any | stderr names `command not found`, `fatal`, `syntax error`, `unexpected EOF`, or `No such file` for a path no task declares | any | **broken**: wrong path, tool or working directory |

A discriminating entry is a forward or falsifier entry on the same task whose `check` is unprobed or healthy. A "test X passes" entry whose test asserts nothing the task changes, such as a suite asserting only an ordering both the old and the new values satisfy, is permanently green even when its probe reads healthy.

Pitfalls that change a verdict:

- A `No such file` naming a path a task's `files` marks `(new)`, or a `command not found` naming a binary a task builds or installs, is the expected pre-state of a forward negative control, not a broken command. Judge such an entry by its positive control.
- A pipeline's exit status is its last stage's, so a fatal first stage can still read as a healthy miss. When a verdict surprises you, read the entry's `check` stage by stage before believing it.
- A quoting slip silently runs a different program: inside double quotes an unescaped `$1` expands in the calling shell, and the command then tests something else.
- A `check` that needs a working directory carries `cd <dir> &&` inside it; the probe's shell discards any other.
- Known traps that read as correct: `awk '/^## X/,/^## /'` yields one line, because a range start also tests the end pattern on its own record and `## X` matches `^## `; a `git diff … | grep -vE '^[+-]\s*(\*|/\*|//)'` comment-only filter rejects every correct edit to a file whose block comments use bare prose continuations; `grep visiblebox` misses the two-word "visible box" actually in the file.
- A probe the environment could not run, such as a tool installed only on another machine or a platform-specific binary, is not evidence about the command.

The gate proves a named test from the suite's results and fails an accept entry whose selection matches no passed test. So the fix for a check that can pass with no test run is a selection narrow enough to name the test, never a pipe into `grep` and never a second command for the same test.

## Fence or finding mapping

This check writes findings, no fence. Every row has `lens = "check:two-control-probe"`, `target` the entry, `task:<ref>.spec.accept[<n>]`, `file` the flow's task store and `symbol` the task ref. `expect` is the whole entry as `tasks show` prints it, with `probe` left out, and `new` the corrected entry. `evidence` carries the stored verdict and its control exit codes, or for an entry judged by reading, the lines of the `check`, the `positive` or the named test that decided it. Severity follows the verdict:

- **unsatisfiable** — `critical` defect; `evidence` holds both controls' outcomes, and `fix` and `new` give the corrected command.
- **permanently-green** — a defect at the severity the Vacuous entry rule of [`falsifiability`](falsifiability.md#fence-or-finding-mapping) gives, naming the assertion that would bind the changed values. A verdict reached by reading a test rather than running it is graded `medium`, with `counter` naming the narrow run that would settle it.
- **broken** — `critical` defect; the fix rewrites the command so it fails when its behaviour does not hold.
- **vacuous** — a defect at the severity the Vacuous entry rule of [`falsifiability`](falsifiability.md#fence-or-finding-mapping) gives; `fix` rewrites the entry to discriminate.
- **guard-alone** — `critical` defect; `fix` rewrites the entry to discriminate, or adds the forward or falsifier entry that a guard needs beside it.
- **healthy** — not a finding; it is counted in the coverage note.
- **probe-absent** — a defect with no `proof`, at the severity its entry would earn by reading, or `minor` when reading finds nothing wrong.
- A probe the environment could not run is `advisory` with `angle = "risk"`, naming what the executor's machine needs; never a defect.

A defect whose corrected command or assertion is known carries no `blocked_on`; one where binding the change needs a test the plan does not yet have carries `blocked_on = "design"`, naming the unbound change in `blocked_missing` and the test the plan must gain in `blocked_contract`. A per-task entry that a `plan-executor` cell may also raise keeps the task ref in `symbol`, so the matcher pairs the two rows. The coverage note counts the entries read, those judged by reading and those with no verdict. A candidate you cleared goes in the rule-out file with its reason.
