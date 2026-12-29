# Replan: drain step 6

Read from [drain.md](drain.md), step 6, only when a row of the milestone is not `done` or the run left a replan input; a clean drain reads none of it. `<slug>`, `<id>`, `<scratch>` and `<round>` mean what they mean in [drain.md](drain.md).

The replan turns what the run found into task changes, through audited verbs, each row carrying a `reason` that says why. Intent stays where approval froze it: a change to a task's `outcome` that alters what the milestone delivers, to a success criterion, or to a decision goes to the user, as a parked row (below), never through the replan; a gate fix row asks before its launch instead, by the decision check of [gate-fix.md](gate-fix.md). A platform fact a re-spec or a new row's spec states follows the outside-facts rule of [SKILL.md](../SKILL.md), section "Your role".

**A row of a cleanup milestone is never replanned.** When the milestone's `support` is `cleanup`, a row that is `failed` or `parked`, or that the table below would re-spec, widen, split or park, is taken out by [area-cleanup.md](area-cleanup.md), section 6. The rest of the table holds for it.

| Input | What the replan does |
|---|---|
| A premise that `fails` (from run-milestone step 3) | Re-spec the task against the code that is there, or drop the premise when the task does not rest on it. When the outcome rests on it, park the row for the user |
| A premise that is `broken` | Fix its `check`; the code is not in question |
| A task skipped because its `after:` premise could not hold yet | Nothing; it runs in a later launch once its target is `done` |
| A `failed` task with a non-empty `needs_files` | Widen its `files` by "Widening a row from `needs_files`", below |
| Any other `failed` task | Read its note. Re-spec it (outcome wording, `accept`, `means`, `constraints`), widen its `files` when it needed another file, or split it with `tasks add-many` |
| A deviation from a `suggested` means | Nothing for the task itself. When a pending task's spec assumed the means the worker left, re-spec that task |
| A handover | Write it ([finish.md](finish.md), step 9) |
| `error` or `no-return` | Relaunch unchanged once. A second such return for the same task parks it |
| An out-of-lane edit a note accounts for | Widen that task's `files` |
| A note reporting breakage the milestone's work caused in a file no row holds | Mint a fix task holding that file in this milestone (New tasks, below) before the gate, which would otherwise spend a fix round finding it |
| A project-required check an attempt records as `not-run`, found by [drain.md](drain.md), step 3's "Required checks left not run" | Mint the fix task that section describes, before the gate, unless only a person can lift the reason it was not run |
| A clear, small debt a worker reported in the milestone's own files | Mint a row that fixes it, at most three a milestone, by "Small debts", below |
| An escalation naming something wrong with a task of this milestone | Treat it as the input it describes: a re-spec, a widened `files` or a new task |
| A row with an empty `files` or no spec, dropped at launch | Give it its files or its spec. A row with no spec has no executor, so it cannot be dispatched |

**Never up a tier.** A false premise or a `failed` task is replanned, never relaunched unchanged on a stronger executor: a task written against code that is not there, or a spec that left a choice open, stays wrong whoever runs it. The replan changes what the task says; when the re-spec leaves a choice the plan cannot settle in advance, the same row may also move `executor` from `lite` to `deep`, and its `reason` says what the re-spec changed and why the choice remains. An `executor` change with nothing else moved is the escalation this rule forbids. A `failed` or `parked` apply row follows [apply-rows.md](apply-rows.md), section "Failure on an apply row", instead.

**Parking a row yourself.** When a replan input needs a person, set the row `parked` and write its note yourself, so every parked row has one:

```bash
tomlctl tasks update <n> --slug <slug> --status parked
```

Write the note with the Write tool to `docs/flows/<slug>/notes/run/task-<n>.md`, replacing any note there: `Status: parked — <one line>`, then the evidence and the decision that would unblock it. A worker relaunched on the row later reads that note before replacing it.

## The audited update

Stage the rows in `<scratch>/implement-<id>-<round>-replan.toml`. Each row names its task by `id` (or `ids`), carries the fields it moves, and a `reason`:

```toml
[[record]]
id = 7
reason = "premise 0 fails at HEAD: parse_row moved to rows.rs; the task now edits it there"
[record.set]
files = ["tomlctl/src/rows.rs", "tomlctl/tests/rows.rs"]
[record.spec]
outcome = "parse_row rejects a row with no ref"
constraints = ["Keep the error kind validation"]

[[record]]
id = 9
reason = "the lite spec left the retry bound open; the bound is now stated as three attempts"
[record.spec]
constraints = ["Retry at most three times, then return the last error"]
```

```bash
tomlctl tasks update --slug <slug> --ndjson <scratch>/implement-<id>-<round>-replan.toml
```

Each field a `spec` supplies replaces the stored one and the others stay, so a list such as `constraints` is re-issued whole: read the current spec first with `tomlctl tasks show <n> --slug <slug> --with spec`. The batch is all-or-nothing; a refusal names the row, and nothing has moved.

## Widening a row from `needs_files`

A `failed` row whose index entry carries a non-empty `needs_files` is widened mechanically, with no re-spec. Its note gives one line per path saying why the task needs it. A path the note does not justify, with no such line or a reason that does not show the task needs it, is not widened: park the row yourself (above), naming the path, and the user decides. So is a path the plan forbids: one under `.claude/` or `docs/flows/<slug>/`, or one the brief's Non-goals or the row's `constraints` rule out. An entry whose `error` says its `needs_files` was dropped is any other `failed` task.

For each justified path, list the rows already holding it:

```bash
tomlctl tasks list --slug <slug> --where-contains files=<path> --select id,status,agent,commit,milestone --lines
```

A holder is another row that is `pending`, or started: a set `agent` and an empty `commit`. A committed row is not one.

- **No holder.** Add the paths to the row's `files` and reset it to `pending`, in one audited row whose `reason` quotes the note's line for each path. `files` is re-issued whole, the stored paths first.
- **A holder.** Order the two rows, then widen as above in the same audited row. The first of these that fits orders them:
  - A started holder in a later milestone has edits in the file that this milestone's commit would sweep in: do not widen, park the widened row yourself (above), and name both rows.
  - A dependency path already runs between them in either direction: keep it. The holder is then in `tomlctl tasks closure --slug <slug> --task <n> --up` or `--down` for the widened row `<n>`.
  - A `pending` holder in a later milestone needs the widened row, through its own `set.needs`, re-issued whole on the holder's own row in the same batch. The other direction would hold this milestone behind it.
  - Any other holder is needed by the widened row, through `set.needs`, re-issued whole like `files`.

```toml
[[record]]
id = 11
status = "pending"
reason = "needs_files from task-11.md: \"tomlctl/tests/output_options.rs: the new verb needs its case in the table\""
[record.set]
files = ["tomlctl/src/plan/emit.rs", "tomlctl/tests/output_options.rs"]
needs = [8, 10]
```

The row keeps its `agent`, so its earlier edits stay its own, and the relaunch below dispatches it again.

## New tasks

A split, or work no task covers, is minted with `tasks add-many` in the same milestone. The fix task of a gate round ([gate-fix.md](gate-fix.md), "Mint the milestone's own failures") takes the same shape:

```toml
[[record]]
title = "Restore the parked count in the digest"
effort = "S"
milestone = "<id>"
files = ["tomlctl/src/plan/view.rs"]
needs = [4]
reason = "gate <id> round 1: plan::view::tests::digest_counts_parked fails, expected 1 parked task, got 0"

[record.spec]
outcome = "The digest counts parked tasks under counts.tasks"
constraints = ["Change no other digest key"]
precedent = ["extend tomlctl/src/plan/view.rs"]
executor = "lite"

[[record.spec.accept]]
behaviour = "The digest test passes"
check = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- plan::view::tests::digest_counts_parked"
kind = "forward"
writes_build = true
run_by = "worker"

[[record.spec.means]]
text = "Count from the status tally the digest already builds"
binding = "suggested"
detail = "A second pass over the rows would repeat the tally"
```

A `means` entry is a table with `text`, a `binding` of `required` or `suggested`, and `detail`; a bare string is refused.

```bash
tomlctl tasks add-many --slug <slug> --ndjson <scratch>/implement-<id>-<round>-add.toml
```

Every minted row carries a `spec` with an `outcome`, a `precedent`, at least one `accept` entry with a `check` and a `kind`, and an `executor` of `lite` or `deep`. `precedent` names the code the row builds on, or `none found: ` and the search that was run, by the rule of [write-and-prove.md](../../plan-engine/references/write-and-prove.md#3-write), section 3. A row without a spec is a `plan/task-no-spec` error and gives the Workflow no executor. `milestone` names this milestone, so its rows are part of this gate and this commit. The worker's `plan task-check` call runs each accept entry its task owns as worker and, under the build lock, each test check the gate list turns into a proof or keeps as a command, and the gate runs or proves every gate-owned check again. An entry with `run_by = "worker"` is a fix row's reproducer ([gate-fix.md](gate-fix.md)), run by the fix worker's `plan task-check` calls even when it builds, and `plan emit launch-args` marks its task `builds`, whose cap is in [run-milestone.md](run-milestone.md), "Write the args file".

**`needs` follows the files.** A minted row needs the latest row already holding each of its files, counting only holders in this milestone or already `done`: needing a row of a later milestone would hold this milestone behind it. List the holders of each path and put the highest such id in `needs`:

```bash
tomlctl tasks list --slug <slug> --where-contains files=<path> --select id,status,milestone --lines
```

After the mint, order the new row against each unfinished later-milestone holder by the list under "A holder" in "Widening a row from `needs_files`", above, reading the new row for the widened row; each update goes through "The audited update", above.

Two rows that claim one file with no dependency path between them are a `dag/unreachable-claim` warning from `plan check`, and a fix task minted in a later gate round on the same file needs the earlier fix task for the same reason.

The output's `rows[].id` are the new ids; a dependent of a split task gains the new ids in its `needs` through `set.needs` on an update row.

**Edits follow their files.** A split keeps the original row and re-specs it as one of the pieces, so it keeps its `agent`; `add-many` mints every other piece with an empty `agent`. When a split or a narrowed `files` moves an uncommitted path onto another row, give that receiving row the original row's `agent`, so the pre-flight still reads the edits there as the flow's own. The uncommitted paths are the lines this prints, one unquoted path per line, so a path with spaces or non-ASCII characters compares byte for byte with a row's `files`:

```bash
tomlctl plan drift --slug <slug> --uncommitted --get uncommitted_files
```

Then move the `agent`:

```bash
tomlctl tasks update <n> --slug <slug> --agent <name>
```

`agent` is not a plan field, so this needs no `reason`.

## Small debts

A `tangential` entry of kind `debt` or `defect` becomes a row of this milestone when all of these hold:

- it names its fix in `proposal`;
- it is clear and small and settles no direction, by the first and fourth tests of the `cleanup` tag ([in-a-flow.md, section 3](../../backlog-capture/references/in-a-flow.md#3-sort-what-a-run-raised));
- every file the fix edits is in the `files` of a row of this milestone;
- it is no copy, which the duplicate check settles;
- the milestone's `support` is not `cleanup`;
- the milestone has no finished `duplicates:<id>` run and no recorded gate run, since the row has to come before both.

These print the entries of every run of the milestone, the rows already minted for one, in any session, and what the last test asks:

```bash
tomlctl items list .claude/flows/<slug>/plan.toml --array attempt --where milestone=<id> --where-has tangential --select task,tangential --lines
tomlctl items list .claude/flows/<slug>/tasks.toml --array changes --where-prefix "reason=debt <id>: " --select ref,reason --lines
tomlctl items list .claude/flows/<slug>/plan.toml --array run --where step=duplicates:<id> --select finished,outcome --lines
tomlctl items list .claude/flows/<slug>/plan.toml --array gate_round --where milestone=<id> --select round,outcome --lines
```

Take at most three a milestone, those already minted included, the clearest first. Each is a row by "New tasks", above. Its `reason` reads `debt <id>: task <n>: <the entry's summary>`, and a constraint says that nothing but what the entry names may change. Every other entry waits for [finish.md](finish.md), step 8.

## Relaunch or stop

After the replan, go back to run-milestone step 3 with `<round>` raised by one when at least one row of the milestone is `pending` with every need `done` or itself pending in the milestone. Step 3 runs the premises that need it; the launch rebuilds the dispatch set and confirms it with `tasks ready --milestone`.

Stop relaunching when a launch moved no row to `done` and the replan moved no field: the same args would run the same way. A grant [drain.md](drain.md), step 5a, wrote on a `done` row is not a moved field, since it records work already done; one written on a `failed` or `parked` row is, so that row relaunches once on its widened files or amended spec, a `parked` one once it is unparked. Go on from [finish.md](finish.md), step 8, with what is left; the commit does not run, and each row still `failed` goes under the report's `failed:` section with that as the reason relaunching stopped.

When every row of the milestone is `done`, go on by [drain.md](drain.md), step 6, "When every row is done".
