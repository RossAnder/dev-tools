# Gate fix rounds

The gate's fix path, read only when a gate run of [gate.md](gate.md), step 7, holds a `fail`: the pre-gate rounds, the rerun at base, routing base failures to the user, minting the milestone's own failures, gating again, and the round cap. A gate that passes first time never reads it. `<slug>`, `<id>`, `<scratch>`, `<runs>` and `<round>` mean what they mean in [gate.md](gate.md), and every question this file puts to the user follows the `v2-dialogue` rule stated there.

### Fix rounds

A `fail` is a drain input. A round is spent only on failures the milestone caused, so first rerun the failures at the milestone's base, then route what also fails there, then mint fix tasks for the rest. A `flaky` or `fixed` command passed in the runner itself: it is never rerun at base and mints nothing.

**A pre-gate round.** A run the record marks `pre_gate`, its record printing `"pre_gate":true`, failed only on task checks the workers left unpassed or on format, lint and type-check commands, so the runner ran no suite after them. Its failures go through this file like any other, base rerun included, and its fix rows are minted as any round's are; how it counts against the cap is in "Two rounds at most" below.

#### Rerun at base

At the gate the milestone's work is uncommitted, so `HEAD` is its base. Run this once per recorded gate run with a `fail`, full or narrow, after any `--rerun` of the same drain and before you mint any fix row of this failure, over the `fail` commands of the round's latest run as it then stands; a `timeout` is not among them. `<n>` is the round that run was recorded under. The base rerun is four calls; every command runs in the repository's one base tree, never in this conversation.

1. **Provision the base tree** with no `--at`, which creates the repository's one base tree under the user cache directory, or moves the one already there to `HEAD`, keeping its ignored build output so a build there is incremental:

   ```bash
   tomlctl gate base add --link <path> --copy <path> --overlay <path>
   ```

   It checks `HEAD` out detached with `core.autocrlf=false` and `core.longpaths=true`, links each `--link` directory from the main tree, copies each `--copy` file, brings in the ignored files of each `--overlay` directory, and installs nothing; every path is checked against the revision before the tree is touched. It prints `{at, rev, reused, linked, overlaid, copied, missing}`; `<tree>` below is its `at`. The `--link`, `--copy` and `--overlay` paths are the full list's `base.links`, `base.copies` and `base.overlays` when it prints `base`, and only those. When it prints none, choose them yourself: a `--link` for each dependency directory the failing commands need that the checkout does not hold (a `node_modules`, say), an `--overlay` for a directory the checkout holds whose ignored files they read, and a `--copy` for each untracked or ignored env file they read (a `.env`, say), which a worktree does not carry. A path it reports under `missing` is not an error. A refusal names the flag to use instead; the tree is not touched, and every failure of the run is the milestone's own.
2. **Write the base list** into its own run directory, `<D>` being `<runs>/gate-<id>-<n>-base-<k>`, `<k>` counting this round's base runs from 1, with every `--hold` the round's gate-list calls carried:

   ```bash
   tomlctl plan emit gate-list --slug <slug> --milestone <id> --narrow <n> --base --run-dir <D>
   ```

   It holds every failing command of the run, in the run's order: each as its narrowed rerun, with its failed ids filled in, and as a skip entry when it is not rerun at base, which is a command the record marked `base = "skip"` (every path its failure names is new in the milestone, so it cannot predate it), a held command, or a forward accept check, which fails at base by construction. The milestone's cleanup command, when it declares one, follows as an entry that always runs last and writes no block.
3. **Run it in the base tree**, launched in the background as [gate.md](gate.md), step 7, launches the gate, and read its compact result the same way:

   ```bash
   tomlctl gate run-list --run-dir <D> --cwd <tree>
   ```

4. **Record it.** Its `blocks.txt` answers the round's failing commands one for one, a skip entry by a `skip:` line in its place, so you write no blocks file:

   ```bash
   tomlctl plan run gate --slug <slug> --milestone <id> --round <n> --base --blocks <D>/blocks.txt
   ```

The tree is not removed after the run, so the next base rerun builds incrementally; [finish.md](finish.md) removes it once the flow's last milestone is committed. A stopped base runner is reaped by [gate.md](gate.md), "A stopped runner", with the base tree's lock paths.

The record prints one `commands` entry per failing command, with `base_checked`, `base_failed_ids`, `base_whole_failed` and `base_failure`. A command's own failures are its `failed_ids` less its `base_failed_ids`, or the whole command when it failed whole and is not a `base_failure`, or every failure of a command left `base_checked = false`.

#### Base failures go to the user

The ids in `base_failed_ids`, and a whole command whose `base_failure` is true, predate the milestone: they mint no round-counted fix. Read the waivers the milestone already holds, and the backlog items earlier rounds captured, first:

```bash
tomlctl items list .claude/flows/<slug>/plan.toml --array gate_accept --where milestone=<id> --where kind=base --select round,commands --lines
tomlctl backlog list --grep 'base failure in <slug> milestone <id>' --select id,summary --lines
```

A base failure either names is already routed: it is never asked about again, in this round or a later one. Put every other one to the user through `AskUserQuestion`, one question per command and at most four per call, naming the command, its base-failing ids and the base rerun's summary, with these three options, the one you recommend first. "Backlog it" is the leave-it option: it changes no code and keeps the failure on record.

- **Fix it here.** Mint its fix rows as below, outside the round count: their `reason` opens `base <id>: ` instead of `gate <id> round <n+1>: `.
- **Backlog it.** Capture one backlog item for it by [finish.md](finish.md), step 8's check and add, its summary opening `base failure in <slug> milestone <id>: ` and naming the command and ids, with `--flow <slug>`.
- **Waive it.** Its description reads "Waived: it fails at the milestone's base, so it predates this work." Capture the backlog item as above, then record a gate acceptance of kind `base`, naming only the base-failing ids, staged with the Write tool as `<scratch>/implement-<id>-<n>-base-accept.json`, `why` being that description, or the user's note when they wrote one:

  ```json
  {"kind": "base", "why": "<the picked option's description, or the user's note>", "backlog": "<the captured item id>", "commands": [{"command": "<the round's failing command>", "failed_ids": ["<a base-failing id>"]}]}
  ```

  ```bash
  tomlctl plan run gate --slug <slug> --milestone <id> --round <n> --accept --json @<scratch>/implement-<id>-<n>-base-accept.json
  ```

  `command` names the failing command as the run holds it or the full command its entry's `narrows` names. The record stores it as the full command, so the waiver routes the same failure in a later full or narrow run. `failed_ids` is a subset of the command's `base_failed_ids`; it is empty only for a command whose `base_whole_failed` is true. A `base` record does not by itself let the milestone commit.

**Routed base failures at the commit.** A base failure backlogged or waived, here or in an earlier round, stays routed: when it fails again in a later gate run it mints nothing and is treated as passing. The first full gate run whose only failures are routed base failures passes the gate: record one acceptance naming them all, of kind `accept`, with `why` "Only routed base failures remain", `backlog` the captured item (the first, when there are several, the rest named in `why`), by the same verb and a payload staged as above, and go to the commit. A narrow run whose only failures are routed base failures goes on to the full list, by "Gate again" below.

#### Mint the milestone's own failures

Read each failed command's `failed_ids`, `paths` and `tail` in the runner's compact result for the milestone's own failures, and `<D>/result.json` only for a command that failed more than the ten ids the result prints, then mint fix tasks in this milestone through `tasks add-many`, in the row shape of [replan.md](replan.md), "New tasks", one per separable cause across all of them. A build or compile failure usually explains the failures after it: mint for that cause, not for its echoes. A proof that failed, an accept check the record judged from a suite gate's ids, its row carrying the summary `no passed test matches <pattern>` or naming the failed tests that match it, mints a fix row as a failed accept check does.

- `files` are the files the failure points at, whichever task last wrote them.
- `accept` holds the narrowest command that reproduces the failure, usually the failed test by id, with `run_by = "worker"`, and `writes_build = true` when it builds: the worker's `plan task-check` calls run its own reproducer, and the pool runs such rows one at a time. It replaces a gate-owned reproducer; the failing gate command still covers the behaviour.
- `executor` is `lite` when the failure names its fix, and `deep` when finding the cause is part of the work.
- `reason` opens `gate <id> round <n+1>: `, `<n>` being the round of the run that failed, then the failing command and test ids. That prefix is how a later invocation counts the rounds already spent, and how the narrow list finds the round's fix rows.
- A platform fact the row's spec states follows the outside-facts rule of [SKILL.md](../SKILL.md), section "Your role".

**Carry the cause forward.** A gate failure is often a rule the plan did not state, such as a new verb needing its case in a table-driven test, or a doc lint over a file kind. A pending row that does the same kind of work, in this milestone or a later one, will fail its own gate the same way. For each cause, list the pending rows that hold the failing file or add the same kind of thing, and give each a `constraints` entry naming the rule and the check that enforces it, through the audited update of [replan.md](replan.md), with a `reason` opening `carried from gate <id> round <n>: `, which the round count below does not match.

**Check each fix row against the decisions.** Before the relaunch, read each new fix row's worker view:

```bash
tomlctl plan view --slug <slug> --for worker --task <n>
```

Its "Decisions binding this task" section holds every decision bound to the row's files, or to a task holding one of them. When the row's `outcome` or `constraints` depart from a decision shown there, ask the user before the launch, through `AskUserQuestion`, whether to amend the decision or reshape the fix; this replaces parking for fix rows, which [replan.md](replan.md) does for any other change to a decision. An amendment is one `plan decide` row on the decision's own `id`, staged as a `.toml` record file, with the new `decision`, `provenance = "user-confirmed"`, the picked label, or the user's note when they wrote one, in `evidence`, and `binds` re-issued whole with the fix row's id added (read the stored list first with `tomlctl items list .claude/flows/<slug>/plan.toml --array decision --where id=<decision-id> --select binds --lines`):

```bash
tomlctl plan decide --slug <slug> --ndjson <scratch>/implement-<id>-<n>-decide.toml
```

A reshaped fix is an audited update of [replan.md](replan.md) that brings the row back inside the decision.

**Gate again.** Relaunch through run-milestone step 3, and when every row is `done`, gate the narrow list of the round that failed, `<n>`, written into a run directory `<D>` of round `<n+1>`, `<runs>/gate-<id>-<n+1>-<k>`, with every `--hold` of the round carried:

```bash
tomlctl plan emit gate-list --slug <slug> --milestone <id> --narrow <n> --run-dir <D>
```

It prints `{commands, scope: "narrow", run_dir}`: each command that failed or timed out in round `<n>`'s latest run, as its stored rerun with the failed ids filled in or else whole, then the gate-owned accept checks of the round's fix rows and of any base fix rows added since that run. Each entry carries `narrows`, the full command it stands for, and the tier, budget, `rerun` and `locks` the full command carries. An entry whose `narrows` is a held command, in the full list's `held` or named by `--hold`, stays out of the directory and is printed under `held`, for the held run of [gate.md](gate.md), step 7, written with `--narrow <n> --held`. Run the directory in the background and read its result as [gate.md](gate.md), step 7, does, then record it as round `<n+1>` with `--narrow`, `<n+1>` being the round of the fix rows it gates:

```bash
tomlctl plan run gate --slug <slug> --milestone <id> --round <n+1> --narrow --blocks <D>/blocks.txt
```

When the narrow run fails, it is a failed round like any other: rerun at base, route and mint as above, the new fix rows' `reason` opening `gate <id> round <n+2>: `, and gate again with `--narrow <n+1>`. When every command passed, or its only failures are routed base failures, run the full list once, built against the round whose failure opened this fix round, into the round's next directory:

```bash
tomlctl plan emit gate-list --slug <slug> --milestone <id> --after-round <n> --run-dir <D>
```

Run it as [gate.md](gate.md), step 7, does, and record it in the same round, `--round <n+1>` without `--narrow`, as that round's next run. When it prints `"narrowed": true`, every file of the milestone changed only in whitespace since round `<n>`: the directory holds only its `commands`, the ones round `<n>` did not pass, and name each `carried` command in the gate summary of the closing report as passed in round `<n>`. With `"narrowed": false`, the directory holds the full list. A full run that passes passes the gate; one that fails opens round `<n+2>` the same way, its fix rows gated next with `--narrow <n+1>`.

**Two rounds at most.** Count the rounds already minted for this milestone:

```bash
tomlctl items list .claude/flows/<slug>/tasks.toml --array changes --where-prefix "reason=gate <id> round " --select ref,reason --lines
```

A `base <id>: ` row is not counted. Then read the runs the record marked `pre_gate`:

```bash
tomlctl items list .claude/flows/<slug>/plan.toml --array gate_round --where milestone=<id> --where pre_gate=true --select round,seq --lines
```

Fix round `<m>` is a pre-gate round when the run that opened it, the latest run of round `<m-1>`, is among them. The rounds spent are the highest `<n>` the first call printed, less the number of pre-gate rounds, at most two: a third pre-gate round in one milestone is counted like any other. The cap is two, plus one for each `extra-round` acceptance the milestone holds, which `tomlctl items list .claude/flows/<slug>/plan.toml --array gate_accept --where milestone=<id> --where kind=extra-round --select round --lines` lists. A gate run, narrow or full, that fails after the last round the cap allows, on anything but routed base failures, mints nothing until the user settles it, unless the record marks it `pre_gate` and the milestone has had fewer than two pre-gate rounds: its round is then minted as any round is, since it will not be counted.

**Past the last round.** Settle a `timeout` first by the rerun of [gate.md](gate.md), step 7, since an acceptance is refused while the round's latest run holds one. When that latest run is narrow, run the full list of "Gate again" first, recorded in the same round, then its rerun at base, since an acceptance of kind `accept` is refused while the round's latest run is narrow, and ask about that full run's failures; when it passes, the gate has passed. Then ask through `AskUserQuestion`, naming each failing command, its `failed_ids` and the rounds spent, with these three options, the one you recommend first; "Leave it uncommitted" is the leave-it option. The two that record stage a payload with the Write tool as `<scratch>/implement-<id>-<n>-accept.json`, `{"kind", "why", "backlog", "commands": [{"command", "failed_ids"}]}` in the base waiver's shape, `why` being the picked option's description, or the user's note when they wrote one, and record it with `tomlctl plan run gate --slug <slug> --milestone <id> --round <n> --accept --json @<scratch>/implement-<id>-<n>-accept.json`, `<n>` the round of the latest gate run:

- **Accept and commit.** Its description reads "Accepted past the last fix round; the failures are followed up in the backlog." Capture one backlog item of kind `debt` for the failures first, by [finish.md](finish.md), step 8's check and add, taking the id of an open item `backlog check` finds for the same failures; then record kind `accept`, naming every failing command of the round's latest run with its `failed_ids` and that item as `backlog`, and go to the commit ([finish.md](finish.md), step 10). The report prints the acceptance by [report.md](report.md).
- **One more fix round.** Its description reads "One more fix round granted past the cap." Record kind `extra-round` with `backlog` empty, naming the failing commands, then mint the round's fix rows as above: the record raises the cap by one, and the round count reads it.
- **Leave it uncommitted.** Go on from [finish.md](finish.md), step 8, without the commit, and report the milestone in `needs_human` with each failing command, its `failed_ids` and the round count. Its fix rows stay `done` and its edits stay in place for the user.
