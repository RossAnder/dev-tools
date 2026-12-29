# Gate fix rounds

The gate's fix path, read only when a gate run of [gate.md](gate.md), step 7, holds a `fail`: the pre-gate rounds, the rerun at base, routing base failures to the user, minting the milestone's own failures, gating again, the round cap, and moving a gate out of the milestone at the user's say-so. A gate that passes first time never reads it, and neither does a run that owes only held commands or unjudged proofs: it records `outcome` `pass` with `gate_passed` `false` and its `owes`, it is no fix round and opens none, and it is settled by the held run of [gate.md](gate.md), step 7. `<slug>`, `<id>`, `<scratch>`, `<runs>` and `<round>` mean what they mean in [gate.md](gate.md), and every question this file puts to the user follows the `dialogue` rule stated there.

### Fix rounds

A `fail` is a drain input. A round is spent only on failures the milestone caused, so first rerun the failures at the milestone's base, then route what also fails there, then mint fix tasks for the rest. A `flaky` or `fixed` command passed in the runner itself: it is never rerun at base and mints nothing.

**A pre-gate round.** A run the record marks `pre_gate`, its record printing `"pre_gate":true`, failed only on task checks the workers left unpassed or on format, lint and type-check commands, so the runner ran no suite after them. Its failures go through this file like any other, base rerun included, and its fix rows are minted as any round's are; how it counts against the cap is in "Two rounds at most" below.

**A cleanup milestone gets no fix round.** When the milestone's `support` is `cleanup`, run the rerun at base and route its base failures as below, but mint nothing for the milestone's own failures: take out the rows they point at and run the full list again, by [area-cleanup.md](area-cleanup.md), section 6.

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

   It holds every failing command of the run, in the run's order: each as its narrowed rerun, with its failed ids filled in, and as a skip entry when it is not rerun at base, which is a command the record marked `base = "skip"`, a held command, or a forward accept check, which fails at base by construction. The record marks `base = "skip"` when the command cannot predate the milestone: every target path it names (its `cd`, its manifest path, its scope's paths) exists in the working tree but not at `HEAD`, as a test project the milestone added, even when its log names no path; or every repo path in its log that [counts](../../tomlctl/references/plan-task-check.md#outcomes-and-exit) is new in the milestone. When the running entries need a build gate first, such as a `dotnet build` before a `--no-build` test, the list puts it ahead of them in tier `setup`, which writes no block. When a `setup` entry does not pass, every later entry is left `not_run`, so each of those commands is left unchecked at base: the base could not be built, and its failures stay the milestone's own. The milestone's cleanup command, when it declares one, follows as an entry that always runs last and writes no block.
3. **Run it in the base tree**, launched in the background as [gate.md](gate.md), step 7, launches the gate, and read its compact result the same way:

   ```bash
   tomlctl gate run-list --run-dir <D> --cwd <tree>
   ```

4. **Record it.** Its `blocks.txt` answers the round's failing commands one for one, a skip entry by a `skip:` line in its place, so you write no blocks file:

   ```bash
   tomlctl plan run gate --slug <slug> --milestone <id> --round <n> --base --blocks <D>/blocks.txt
   ```

The tree is not removed after the run, so the next base rerun builds incrementally; [finish.md](finish.md) removes it once the flow's last milestone is committed. A stopped base runner is reaped by [gate.md](gate.md), "A stopped runner", with the base tree's lock paths.

The record prints one `commands` entry per failing command, with `base_checked`, `base_failed_ids`, `base_whole_failed` and `base_failure`. A command whose base run failed with no parsed ids, where the milestone's run of it failed with ids, is left `base_checked = false` and prints `base_summary`, the base run's summary: the base failed for another reason, such as a project the base does not hold, so it says nothing about those ids. Read `base_summary` to tell a broken base build from a real base failure; never route such a command to the user as a base failure. A command's own failures are its `failed_ids` less its `base_failed_ids`, or the whole command when it failed whole and is not a `base_failure`, or every failure of a command left `base_checked = false`.

#### Base failures go to the user

The ids in `base_failed_ids`, and a whole command whose `base_failure` is true, predate the milestone: they mint no round-counted fix. Read the waivers the milestone already holds, and the backlog items earlier rounds captured, first:

```bash
tomlctl items list .claude/flows/<slug>/plan.toml --array gate_accept --where milestone=<id> --where kind=base --select round,commands --lines
tomlctl backlog list --tag base-<slug>-<id> --select id,summary,problem --lines
```

A base failure either names is already routed: it is never asked about again, in this round or a later one. Put every other one to the user through `AskUserQuestion`, one question per command and at most four per call, naming the command, its base-failing ids and the base rerun's summary, with these three options, the one you recommend first. "Backlog it" is the leave-it option: it changes no code and keeps the failure on record.

- **Fix it here.** Mint its fix rows as below, outside the round count: their `reason` opens `base <id>: ` instead of `gate <id> round <n+1>: `.
- **Backlog it.** Capture one backlog item for it, checked and minted as [finish-reentry.md](finish-reentry.md), "Sort what the run raised", says, but not raised, since the user has just ruled on it. Its kind is `defect`, its `summary` names the failing command and ids, its `problem` says that they fail at the milestone's base too and what the base rerun printed, and it carries the tag `base-<slug>-<id>`, by which a later round finds it. When the check finds an open item for the same failure, record the repeat on it with `backlog seen`, with that tag and the command and ids as its wording, and take its id.
- **Waive it.** Its description reads "Waived: it fails at the milestone's base, so it predates this work." Capture the backlog item as above, then record a gate acceptance of kind `base`, naming only the base-failing ids, staged with the Write tool as `<scratch>/implement-<id>-<n>-base-accept.json`, `why` being that description, or the user's note when they wrote one:

  ```json
  {"kind": "base", "why": "<the picked option's description, or the user's note>", "backlog": "<the captured item id>", "commands": [{"command": "<the round's failing command>", "failed_ids": ["<a base-failing id>"]}]}
  ```

  ```bash
  tomlctl plan run gate --slug <slug> --milestone <id> --round <n> --accept --json @<scratch>/implement-<id>-<n>-base-accept.json
  ```

  `command` names the failing command as the run holds it or the full command its entry's `narrows` names. The record stores it as the full command, so the waiver routes the same failure in a later full or narrow run. `failed_ids` is a subset of the command's `base_failed_ids`; it is empty only for a command whose `base_whole_failed` is true. A `base` record does not by itself let the milestone commit.

**Routed base failures at the commit.** A base failure backlogged or waived, here or in an earlier round, stays routed: when it fails again in a later gate run it mints nothing and is treated as passing. The first full gate run whose only failures are routed base failures passes the gate: record one acceptance naming them all, of kind `accept`, with `why` "Only routed base failures remain", `backlog` the captured item (the first, when there are several, the rest named in `why`), by the same verb and a payload staged as above, and go on by [gate.md](gate.md), "After a passed gate". A gate list marks each command an earlier run of the milestone recorded as a base failure `continue_on_fail`, so a repeat of that failure is recorded `fail` but stops no later tier and the suites still run. Only the run that first met the failure, before its rerun at base, can have stopped a later tier on it: when that run's only failures are routed base failures and it left a tier's commands `not_run`, accept nothing yet; write the full list into the round's next directory with `tomlctl plan emit gate-list --slug <slug> --milestone <id> --run-dir <D>`, with every `--hold` of the round, run it as [gate.md](gate.md), step 7, does, and record it as the same round's next run, `--round <n>` without `--narrow`, then judge that run by this paragraph. Should a run whose only failures are routed base failures still leave a command `not_run` after a failed tier, an acceptance would have to name it and so commit it unrun: never record that one unattended, but put it to the user as "Past the last round" below does, naming each unrun command. A narrow run whose only failures are routed base failures is read as a passing narrow run, by "Gate again" below.

#### Mint the milestone's own failures

Read each failed command's `failed_ids`, `paths` and `tail` in the runner's compact result for the milestone's own failures, and `<D>/result.json` only for a command that failed more than the ten ids the result prints, then mint fix tasks in this milestone through `tasks add-many`, in the row shape of [replan.md](replan.md), "New tasks", one per separable cause across all of them. A build or compile failure usually explains the failures after it: mint for that cause, not for its echoes. A proof that failed, an accept check the record judged from a suite gate's ids, its row carrying the summary `no passed test matches <pattern>` or naming the failed tests that match it, mints a fix row as a failed accept check does.

- `files` are the files the failure points at, whichever task last wrote them. When one of them is covered by the patch or `git status` proof of a `done` row that swapped a surface's version or took it out, bring that proof in line in the same turn, by [finished-look.md](finished-look.md#when-a-later-row-edits-a-proved-file), or it fails the next full list over correct code.
- `accept` holds the narrowest command that reproduces the failure, usually the failed test by id, with `run_by = "worker"`, and `writes_build = true` when it builds: the worker's `plan task-check` calls run its own reproducer, and `plan emit launch-args` marks such a row `builds`, which counts it against `max_build_parallel` (default 2) beside `max_compile_parallel`, with no exclusive build slot. It replaces a gate-owned reproducer; the failing gate command still covers the behaviour.
- `executor` is `lite` when the failure names its fix, and `deep` when finding the cause is part of the work.
- `reason` opens `gate <id> round <n+1>: `, `<n>` being the round of the run that failed, then the failing command and test ids. That prefix is how the narrow list and `plan next` find the round's fix rows; the round count reads the gate record instead, by "Two rounds at most" below.
- A platform fact the row's spec states follows the outside-facts rule of [SKILL.md](../SKILL.md), section "Your role".

**Carry the cause forward.** A gate failure is often a rule the plan did not state, such as a new verb needing its case in a table-driven test, or a doc lint over a file kind. A pending row that does the same kind of work, in this milestone or a later one, will fail its own gate the same way. For each cause, list the pending rows that hold the failing file or add the same kind of thing, and give each a `constraints` entry naming the rule and the check that enforces it, through the audited update of [replan.md](replan.md), with a `reason` opening `carried from gate <id> round <n>: `.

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

When the narrow run fails, it is a failed round like any other: rerun at base, route and mint as above, the new fix rows' `reason` opening `gate <id> round <n+2>: `, and gate again with `--narrow <n+1>`.

**A passing narrow run.** When every command passed, or its only failures are routed base failures, the record's `gate_passed` and `plan next` say whether it closes the gate; never decide it yourself:

```bash
tomlctl plan next --slug <slug>
```

The narrow run stands as the passed gate, and no closing full run is owed, when it covered every failure of the full run before it: it is round `<n+1>` and that full run is the latest run of round `<n>`; that full run left no command `not_run` but held ones, every command it failed has an entry in the narrow run, and every command it timed out was rerun whole there, since a rerun of only the ids it failed before the timeout leaves the tests it never reached unproved; no gate or accept check was added to the milestone since; every row added since is one of that round's fix rows, none added after the narrow run; every held command, a row of the full list's `held` or one a row of that full run or a later run marks `held = "judgement"`, passed in its latest recorded run or is named by an `accept` of the round; and another milestone of the flow follows this one, deferred milestones counted. The flow's last milestone always owes the closing full run, since no later gate would catch a regression a fix row brought in, and a project whose `.claude/gates.toml` sets `close = "full"` at its top level owes it on every milestone. An `accept` of the narrow run that names only held commands settles those commands and never the closing full run, so it is still owed there. When `gate_passed` is true, `plan next` names the step after the gate, `visual`, `look` or `commit`: go there, by [gate.md](gate.md), "After a passed gate", and name in the gate summary of the closing report that the narrow run of round `<n+1>` closed the gate.

**A held command not yet run.** A first full run that fails leaves its held commands, an install or a deploy, unrun: a plan-marked one unrecorded, one held by judgement as a `not_run` row marked `held = "judgement"`. Both stay owed, and the narrow list never names them. So when `plan next` names `gate` after a passing narrow run, every other condition above holds, and a held command of either kind is still owed, run those before any full list. Write the full list's held rows, without `--narrow`, whose own `held` holds only commands that failed, into the round's next directory `<D>`, with one `--hold` for each command a row of that full run or a later one marks `held = "judgement"` that no later row passed, and none when there is no such row:

```bash
tomlctl plan emit gate-list --slug <slug> --milestone <id> --run-dir <D> --hold <command> --held
```

Run it in the background and read its result as [gate.md](gate.md), step 7, does, its "Windows installs" included, with no question to the user: the plan's approval covers them. Record it into the narrow run:

```bash
tomlctl plan run gate --slug <slug> --milestone <id> --round <n+1> --narrow --rerun --blocks <D>/blocks.txt
```

Then read `plan next` again. A held command that fails makes the narrow run a failed round like any other. When another condition is not met, as for the flow's last milestone or under `close = "full"`, the full list comes first and the held rows follow its pass, by [gate.md](gate.md), "Held commands".

**The closing full run.** When `plan next` still names `gate`, run the full list once, built against the round whose failure opened this fix round, into the round's next directory:

```bash
tomlctl plan emit gate-list --slug <slug> --milestone <id> --after-round <n> --run-dir <D>
```

Run it as [gate.md](gate.md), step 7, does, and record it in the same round, `--round <n+1>` without `--narrow`, as that round's next run. When it prints `"narrowed": true`, every file of the milestone changed only in whitespace since round `<n>`: the directory holds only its `commands`, the ones round `<n>` did not pass, and name each `carried` command in the gate summary of the closing report as passed in round `<n>`. With `"narrowed": false`, the directory holds the full list. A full run that passes passes the gate; one that fails opens round `<n+2>` the same way, its fix rows gated next with `--narrow <n+1>`.

**Two rounds at most.** Count the rounds from the gate record, never from the reasons of the rows minted: read the milestone's gate runs that did not pass, full and narrow alike:

```bash
tomlctl items list .claude/flows/<slug>/plan.toml --array gate_round --where milestone=<id> --where-not outcome=pass --select round,seq,scope,pre_gate --lines
```

A failed run of round `<r>` opens fix round `<r+1>`, unless its only failures are routed base failures, which open no round. A run that owes only held commands or unjudged proofs records `pass`, so it is not listed and opens none. The rounds opened are `<h+1>`, `<h>` being the highest round among the runs that opened one; with none, no round has been spent. Base fix rows, whose `reason` opens `base <id>: `, open no round, since no gate run records them. Fix round `<m>` is a pre-gate round when the run that opened it, the latest run of round `<m-1>`, prints `"pre_gate":true`. The rounds spent are the rounds opened less the number of pre-gate rounds, at most two: a third pre-gate round in one milestone is counted like any other. When you are about to mint, count the failed run in hand as opening its round. The cap is two, plus one for each `extra-round` acceptance the milestone holds, which `tomlctl items list .claude/flows/<slug>/plan.toml --array gate_accept --where milestone=<id> --where kind=extra-round --select round --lines` lists. A gate run, narrow or full, that fails after the last round the cap allows, on anything but routed base failures, mints nothing until the user settles it, unless the record marks it `pre_gate` and the milestone has had fewer than two pre-gate rounds: its round is then minted as any round is, since it will not be counted.

**Past the last round.** Settle a `timeout` first by the rerun of [gate.md](gate.md), step 7, since an acceptance is refused while the round's latest run holds one. When that latest run is narrow, it can be accepted as it stands, on the user's say-so, when it covered the full run before it as "A passing narrow run" above says, less the outcome, held-command and last-milestone conditions: it is the round after that full run's, that full run left nothing `not_run` but held commands and every command it failed has an entry in the narrow run, no gate or accept check was added since, and every row added since is one of that round's fix rows. Ask about the narrow run's failures then. Otherwise the record refuses an `accept` of it, naming the `--after-round` list to run: run that full list of "Gate again" first, recorded in the same round, then its rerun at base, and ask about that full run's failures; when it passes, the gate has passed. An "Accept and commit" the record refuses on a narrow run writes nothing: run that full list then, and ask again about its failures. Then ask through `AskUserQuestion`, naming each failing command, its `failed_ids`, each command the run left `not_run` after a failed tier, and the rounds spent, with these three options, the one you recommend first; "Leave it uncommitted" is the leave-it option. The two that record stage a payload with the Write tool as `<scratch>/implement-<id>-<n>-accept.json`, `{"kind", "why", "backlog", "commands": [{"command", "failed_ids"}]}` in the base waiver's shape, `why` being the picked option's description, or the user's note when they wrote one, and record it with `tomlctl plan run gate --slug <slug> --milestone <id> --round <n> --accept --json @<scratch>/implement-<id>-<n>-accept.json`, `<n>` the round of the latest gate run:

- **Accept and commit.** Its description reads "Accepted past the last fix round; the failures are followed up in the backlog." Capture one backlog item of kind `defect` for the failures first, checked and minted as [finish-reentry.md](finish-reentry.md), "Sort what the run raised", says, but not raised, since the user has just ruled on it; when the check finds an open item for the same failures, record the repeat on it with `backlog seen` and take its id. Then record kind `accept`, naming every failing command of the round's latest run with its `failed_ids`, and, with no `failed_ids`, each command that run left `not_run` after a failed tier, which the record refuses to leave unnamed, and each held command the gate still owes that the user leaves unrun, and that item as `backlog`. A held command the acceptance does not name stays owed, and so does an unjudged proof, which no acceptance settles: when the record prints `owes`, run the held directory before the commit, as [gate.md](gate.md), "An owing run at re-entry", writes, runs and records it with `--rerun` into the accepted run. Go on, by [gate.md](gate.md), "After a passed gate", only once `gate_passed` is true: to the commit, or first to the visual pass or the finished look the milestone still owes. The report prints the acceptance by [report.md](report.md).
- **One more fix round.** Its description reads "One more fix round granted past the cap." Record kind `extra-round` with `backlog` empty, naming the failing commands, then mint the round's fix rows as above: the record raises the cap by one, and the round count reads it.
- **Leave it uncommitted.** Go on from [finish.md](finish.md), step 8, without the commit, and report the milestone in `needs_human` with each failing command, its `failed_ids` and the round count. Its fix rows stay `done` and its edits stay in place for the user.

#### Re-scope at the gate

A gate command or a gate-owned accept check fails because what it proves cannot pass inside this milestone: it waits on work a later milestone or an unplanned one does, or on an environment the flow does not have yet. Moving it out is the user's call, never yours. Do it when the user asks for it, or when they pick it from a question you put through `AskUserQuestion` naming the command, its failure and the milestone it would move to, with "Keep it here" as the leave-it option. Then, in this order, `<n>` being the round of the run that failed:

1. **Record the decision.** Stage one decision as a `.toml` record file with the Write tool, `<scratch>/implement-<id>-<n>-rescope.toml`: `decision` naming each moved command and the milestone it moves to, `why` the reason it cannot pass here, `provenance = "user-stated"` when the user asked or `"user-confirmed"` when they picked your option, `door = "two-way"`, `class = "structure"`, `evidence` the user's words or picked label, and `binds` the ids of the rows whose accept checks move. Then:

   ```bash
   tomlctl plan decide --slug <slug> --ndjson <scratch>/implement-<id>-<n>-rescope.toml --new
   ```

2. **Give the moved proof a milestone.** Add one holding each moved command as a gate, with `--defer` to append it for elaboration once the work it waits on is planned, or `--before <later>` to place it ahead of a stored milestone `<later>`, which then runs after it; carry each moved gate's `--gate-rerun`, `--gate-lock` and `--gate-probe` with it. The proof still serves what its old milestone served, so read that milestone's `serves` and `support` first and give the new one the same: `--serves` with its ids, as below, or `--support '<text>'` in its place when it holds that instead:

   ```bash
   tomlctl items list .claude/flows/<slug>/tasks.toml --array milestones --where id=<id> --select serves,support --lines
   tomlctl plan milestone add --slug <slug> --id <new> --goal '<what the moved proof shows>' --gate '<moved command>' --serves <criteria> --defer --reason '<the decision id and why>'
   ```

   A milestone added this way holds no rows. Name it in the closing report with `/plan <slug> --elaborate <new>`, which gives it the rows and gates its proof needs before it runs.
3. **Restate the remaining gates.** `--gate` and `--external-gate` replace the whole lists, so give every gate the milestone keeps, each of its own kind. The update drops the reruns, locks and probes of the removed gates by itself and keeps the kept gates' entries, so pass `--gate-rerun`, `--gate-lock` or `--gate-probe` only to change a kept gate's entries: each replaces its whole list, and an entry naming a removed gate is refused:

   ```bash
   tomlctl plan milestone update --slug <slug> --id <id> --gate '<kept gate>' --reason '<the decision id>: re-scoped at gate <id> round <n>'
   ```

4. **Drop the moved accept checks.** For each row the decision binds, read its spec with `tomlctl tasks show <task> --slug <slug> --with spec`, then re-issue its `accept` list without the moved entries, the rest passed back as printed, in one audited update staged as a `.toml` record file, `reason` opening `<the decision id>: re-scoped at gate <id> round <n>: `:

   ```bash
   tomlctl tasks update --slug <slug> --ndjson <scratch>/implement-<id>-<n>-rescope-tasks.toml
   ```

5. **Gate the re-scoped milestone** with the full list, built against round `<n>`, into the next round's directory `<runs>/gate-<id>-<n+1>-<k>`, run and recorded as "Gate again" records a full run, `--round <n+1>` without `--narrow`:

   ```bash
   tomlctl plan emit gate-list --slug <slug> --milestone <id> --after-round <n> --run-dir <D>
   ```

   The gate list changed since round `<n>`, so no narrow run closes this milestone until a full run of the new list. Round `<n+1>` counts against the cap like any round the failed run opened; a failure of this run is a failed round as above.
