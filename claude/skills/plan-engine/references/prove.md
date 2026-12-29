# Prove

The step between Write and Review, read only when the plan is proved: the store check, the premises, the cold read, which is in [cold-read.md](cold-read.md), and the probes. `<slug>` is the flow and `<scratch>` the session scratchpad, as in [write-and-prove.md](write-and-prove.md). Payloads for `tomlctl` are staged with the Write tool as `.toml` record files, one `[[record]]` per row; no heredocs and no pipes.

## 4. Prove

Prove runs in this order: the store check, the premises, the cold read and its fixes, and the probes last, because any spec edit unprobes the entry it changes.

### 4a. Check the store

```bash
tomlctl plan check --slug <slug>
```

It exits 1 on any error-class finding. `plan stage` names the verb that clears each class; fix every error and re-run until none is left. A `plan/probe-absent` warning is expected here and is cleared in 4d, and so is a `plan/baseline-gate-unproved` warning, by 4d's baseline proofs. The findings on a UI milestone are settled by "UI findings", below. A `plan/spec-no-precedent` warning names a `lite` or `deep` row whose `precedent` is empty; an entry settles it, naming what the task calls, extends or follows, and an entry saying none was found, with the search that was run, is an answer, not a gap. A `plan/precedent-no-use` warning quotes the entries of a row that open with no use word: put `call`, `extend` or `follow` at the front of each, by "The spec rules" in [write-and-prove.md, section 3](write-and-prove.md#3-write). A `plan/extend-outside-files` warning names an `extend` entry whose path the row's `files` do not hold, or that names no path: add the file to the row, or make the entry `call` or `follow` when the task leaves that code as it is, and name the path where it is missing. A `plan/file-only-chain` info finding names `needs` links that exist only because two rows edit one file; where its longest chain is most of the milestone, split that file so the rows can run together, or keep the chain and move on. A `plan/milestone-width` info finding names rows that could start with an earlier milestone; move each to the milestone its `detail` names with `tasks update --ndjson`, or merge the two milestones, unless the boundary is one the [`How many` rule](write-and-prove.md#1-design) calls for, and with `--milestones few` clear every one. A deferred milestone raises none. A `plan/milestone-order-unqualified` warning names milestones that could run before an earlier one; add `--after` where the order matters, otherwise leave it. A moved row that shares a file with a row of its new milestone needs that row, or the other way round, so the two never run together. Three findings hold the milestones against the brief's numbered criteria, and the two warnings among them are settled before approval, not left standing. A `plan/criteria-unnumbered` warning means the brief numbers no criterion: number each one as [Open](open-and-challenge.md#1-open) says, and settle this first, since the other two read the numbers. A `plan/milestone-unserved` warning names a milestone that says neither what it serves nor that it is support work: add `--serves` with `plan milestone update` when it plainly serves a criterion, and otherwise ask the user by "What belongs" in [write-and-prove.md, section 1](write-and-prove.md#1-design), never writing `--support` on your own judgement just to clear it. A `plan/serves-unknown` error names a criterion the brief does not hold: correct the milestone's `--serves`, or restore the number the brief lost. A `plan/generated-output-unheld` warning names a row that holds a generator input without all its outputs; add the output to the row's `files`, or confirm a dependent row holds it. A `plan/file-case-collision` warning names a planned file whose name without its last extension differs from a neighbour's only by letter case; rename it so the two differ by more than case, unless the collision is intended and the project has no rule against it. A `plan/needs-gate-effect` warning names a row that needs a same-milestone row whose external check only the gate runs; the effect will not exist while the row runs, so move the dependent row to a later milestone, or have it produce the effect itself and say so in its `detail`, unless the need is for file order alone.

**UI findings.** A `plan/surface-` finding is settled on the surface's record, which `tomlctl plan surface set` writes whole, or on the row that builds it, by [ui-directions.md](ui-directions.md). None of them is a reason to stop the user again, unless the table says so.

| Finding | Do |
|---|---|
| `plan/ui-capture-missing` | A `--ui yes` milestone holds no surface: plan it by `ui-directions.md`, or correct the call with `--ui no` |
| `plan/ui-milestone-no-states` | Its rows edit files the capture config watches. Judge it again by `ui-directions.md`, section 1. When no arrangement changes, record `--ui no` and leave the warning standing |
| `plan/surface-unknown` | Correct the row's `surface`, or add the surface it names |
| `plan/surface-unbuilt` | Name the surface in the `surface` of exactly one row. Merge two rows that both build it |
| `plan/surface-no-states` | Give it the states worth seeing, by section 4 there |
| `plan/surface-state-shared` | Give one of the states another name. When they differ by a theme the capture command knows and its config does not list, declare it in `themes` of `.claude/ui-capture.toml` instead |
| `plan/surface-must-have-unconfirmed` | Bind the surface's `look` decision to the row that builds it. When the user never confirmed the must-have, set it back to `by = "drafter"`; never record a confirmation they did not give |
| `plan/surface-many-must-haves` | Leave it when the user added them. Otherwise strike what the design document already holds, and any pixel value or arrangement the user did not ask for |
| `plan/surface-part-no-why` | Write the reason, from the picked direction's `notes.md` or the document's "Choosing a part" |
| `plan/surface-passage-dead` | Correct the name against `tomlctl design passages --outline` |
| `plan/design-home-missing` | Run section 2 there. When the user has already said "not now", leave it standing and do not ask again |
| `plan/look-without-states` | In a milestone with surfaces, take the look entry out: the critic and the user judge the look |

A milestone that holds `ui_states` settles its `plan/ui-` and `plan/look-` findings by [ui-layout.md, section 5](ui-layout.md#5-declare-the-states-the-controls-and-the-look-entries).

**Renamed and removed names.** Design can rename or remove a name Surface never swept, and `plan check` cannot see that. For each symbol, key, verb or flag a task's `outcome` renames, removes or reshapes, run the Scope sweep of [open-and-challenge.md, section 5](open-and-challenge.md#5-surface) on the old name now, against the rows as written. Every file with a hit must be in the `files` of a task whose outcome covers that site, tests and documentation included; a hit the plan means to leave is named in that task's `constraints`. A hit in a file no row holds is a missing file or a missing task: fix it with `tasks update --ndjson` or `tasks add-many` before the cold read, because a cold reader looks only at the files its milestone lists and a worker may not leave its own.

### 4b. Premises

Emit a script that runs every `base` premise's `check` of each pending task:

```bash
tomlctl plan probes --slug <slug> --emit --premises > <scratch>/premises.sh
```

Read the script before running it, for the reason 4d gives: each `p` line runs a stored command, and `bash <file>` puts none of them in front of a permission prompt, so this read is the review. Then run it under a timeout:

```bash
timeout 540 bash <scratch>/premises.sh > <scratch>/premises.out
```

Each row of the capture reads `<task>:<premise index>`, `premise`, `sha256=<digest>`, `rc=<code>`, stdout and stderr, tab-separated. `tomlctl plan probes --record <capture> --premises` stores a verdict per premise; read each row's `rc` yourself as well. `rc=0` means the premise holds, and any other code is a false premise. A false premise goes to replanning, never to a stronger executor: rewrite the task, and any task built on it, against what the code holds. When the outcome itself rested on it, that touches intent and goes to the user. `after:<id>` premises cannot hold yet and are not run.

### 4c. Cold read

The cold read runs here, between the premises and the probes, by [cold-read.md](cold-read.md#4c-cold-read).

### 4d. Probes

Probes run last. They cover pending rows' `accept` entries marked `writes_build = false`, each `check` as the negative control and its `positive`, when set, as the positive control. tomlctl runs no probe: it executes only the scripts of a gate or task-check run directory, written from an approved plan's stored checks and the project's `.claude/gates.toml`, so you run each probe, with your own rights.

```bash
tomlctl plan probes --slug <slug> --emit > <scratch>/probes.sh
```

Read the script before running it. Each `p` line runs a stored command, and running it through `bash <file>` puts none of them in front of a permission prompt, so this read is the review.

The script sets no `errexit`, because a healthy negative control exits non-zero and every later line must still run, and it has no timeout of its own. Run it under one:

```bash
timeout 540 bash <scratch>/probes.sh > <scratch>/probes.out
tomlctl plan probes --slug <slug> --record <scratch>/probes.out
```

540 seconds stays under the Bash tool's 600-second ceiling. Exit 124 means the limit cut the run short: the last row in the capture names the last control to finish, and the script line after it is the one that hung. `--record` refuses a capture that does not cover every probeable control, so record nothing from a cut run. Make the hung check narrow, or drop its `writes_build = false` so that no probe runs it and it becomes gate-owned, run by the worker's task check and the milestone's gate, and emit again. A large plan can be probed a milestone at a time with `--milestone <id>` on both `--emit` and `--record`.

`plan probes --record` stores each entry's verdict and prints `{"ok":true,"recorded":[{"task","accept","verdict","reason"}]}`, where `reason` names the control and the rule an unhealthy entry hit. Act on each verdict:

| Verdict | Means | Do |
|---|---|---|
| `healthy` | The check discriminates, polarity as labelled | Nothing |
| `vacuous` | A forward check passes already | Either the work is already done, a false premise to replan as in 4b, or the check tests nothing: rewrite it to fail until the behaviour holds |
| `unsatisfiable` | A forward check fails and its positive control fails too | The command is wrong. Fix the `check` or the `positive`, never the task |
| `permanently-green` | A falsifier fails today | It cannot see this task's change. Strengthen it, or name a check that binds the changed values |
| `guard-alone` | A guard passes with no discriminating entry beside it | Add a `forward` or `falsifier` entry to the same task |
| `broken` | A breakage marker in stderr, a guard that fails, or an unknown `kind` | Fix the path, the tool or the working directory. A `No such file` for a file the task creates means the path belongs on the row's `files` |

Every fix is a `tasks update --ndjson` re-issuing the task's `accept` list, as in [4c](cold-read.md#4c-cold-read), followed by `--emit`, run and `--record` again. `plan check` reports any recorded verdict but `healthy` as `plan/probe-unhealthy`, an error that blocks approval.

After the accept probes, run the gate probes stored at Design. They cover each milestone's `--gate-probe` entries, and, as for the accept probes, you run them, never tomlctl.

```bash
tomlctl plan probes --slug <slug> --emit --gates > <scratch>/gates.sh
```

Read the script, run it under a limit, then record the capture:

```bash
timeout 300 bash <scratch>/gates.sh > <scratch>/gates.out
tomlctl plan probes --slug <slug> --record <scratch>/gates.out --gates
```

A `fails` or `broken` verdict names a gate that cannot pass in this environment. Fix the environment, change the gate, or record a handover; do not leave it to the milestone's drain to find.

**Base declarations.** Then dry-run the base tree of every milestone that is not deferred and declares base links, copies or overlays, so a declaration the checkout cannot take is found now and not at the drain's first base rerun:

```bash
tomlctl items list .claude/flows/<slug>/tasks.toml --array milestones --select id,elaboration,base_links,base_copies,base_overlays --lines
tomlctl gate base add --dry-run --link <path> --copy <path> --overlay <path>
```

Give the second call one flag per stored path of the milestone, and leave out a kind it has none of. It creates nothing, and exits 1 with a `refused` row for each declaration the checkout cannot take, such as a link over a folder the revision holds, which the row's `reason` says to store as an overlay. Fix each refusal with `plan milestone update` and its `--base-link`, `--base-copy` or `--base-overlay` list restated whole, and dry-run again. A path under `missing` is one the main tree lacks today, such as a dependency directory no install has made yet; confirm a step before the gate makes it.

**Gate list sizes.** Read how many commands each milestone's gate list runs and how many accept checks its suite results prove instead:

```bash
tomlctl plan gate --slug <slug> --select gate_lists
```

A milestone whose narrow test checks show as commands rather than proofs has checks the runner module cannot read against its suite gate: a `plan/gate-unrecognised` or `plan/proof-unreadable` warning from 4a names the gate or check, and a `.claude/gates.toml` entry for the runner, proposed by [CI parity](write-and-prove.md#1-design), is the fix. The approval screen shows these counts.

**Baseline proofs.** Last, prove each baseline gate of every milestone that is not deferred, from Design's `--baseline-gate` marks:

```bash
tomlctl items list .claude/flows/<slug>/tasks.toml --array milestones --select id,elaboration,baseline_gates,baseline_proofs --lines
```

A gate whose tool a task of its milestone creates is proved by that task's null-control accept entry ([write-and-prove.md, section 1](write-and-prove.md#1-design), Milestones), which the gate runs once the task is done. Confirm the entry is on the row, then record the proof, naming the task:

```bash
tomlctl plan milestone update --slug <slug> --id <id> --baseline-proof '<gate> :: null-control :: <task-id>'
```

Every other baseline gate is run once on the unchanged tree, before any task has run. Never run one inline: a comparison gate can take many minutes, past this step's limits. Dispatch the `verification` agent once, one-shot, with no `name:` and no `model:`, every such gate a `- ` item of its `commands:` with the `timeout:` the project documents for it, and `keep_going: true`, so one failing gate does not hide the next. Record each block's verdict on its milestone, `pass` for a `pass` or `flaky` block and `fail` for a `fail` or `timeout` one:

```bash
tomlctl plan milestone update --slug <slug> --id <id> --baseline-proof '<gate> :: <verdict>'
```

A later proof of the same gate replaces the earlier one. A `fail` goes to the user before approval, through `AskUserQuestion`, quoting the block's failing lines and the cause you read from them: fix the noise in this plan, by a task or a spec change on the task that owns the tool, then run the proof again; change or drop the gate; or accept the failure and let the drain's base rerun sort the milestone's failures from the base's. When the user accepts it, record a decision whose `provenance` is `user-stated` or `user-confirmed` and whose `decision` text contains the gate's exact command, binding the milestone's rows; `plan check` stops reporting `plan/baseline-gate-unproved` for that gate only then.

```toml
[[record]]
decision = "Accept that `<gate>` fails on the unchanged tree; the drain sorts its base failures from the milestone's."
why = "<the user's reason>"
provenance = "user-confirmed"
door = "two-way"
class = "cost"
binds = ["<task id>"]
evidence = "<the verification block of the baseline proof>"
if_false = "the gate's base failures cost the milestone a fix round"
surfaced = true
```

```bash
tomlctl plan decide --slug <slug> --ndjson <scratch>/baseline-accept.toml --new
```

### 4e. Where the plan stands

```bash
tomlctl plan stage --slug <slug>
```

`stage` reads `review` once the probes are recorded, without checking the cold read, so confirm a `cold-read` row that is `finished` or `skipped` before moving on, as the engine's Re-entry section says; follow `next` for anything else. A spec edit after the probes, from any step, sends the plan back to 4d for the entries it changed.
