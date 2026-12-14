# The needs_human report

The report every invocation ends with, and how it is recorded in the plan store. It is step 11 of [finish.md](finish.md); the commit rules it leans on are in that file.

Every invocation ends with this report, whether it stopped on a parked row, a gate, an error or the last milestone, and records it in the plan store before printing it (Record the report, below). Gather the open items first:

```bash
tomlctl plan view --slug <slug> --for digest
tomlctl tasks list --slug <slug> --where status=parked --select id,checkpoint,title --lines
tomlctl tasks list --slug <slug> --where status=failed --select id,ref,checkpoint --lines
tomlctl items list .claude/flows/<slug>/plan.toml --array attempt --where run_id=<run_id> --select task,deviations --lines
```

`open_items.undone_handovers` lists each handover not yet done as `{id, reason, action, when, done_when, source_task}`, from which the record call below builds the handover entries; `open_items.parked_tasks` lists the parked ids. Every `failed` row goes in the report, whichever path ended the invocation: the reason relaunching stopped is the stop rule of [replan.md](replan.md), "Relaunch or stop", when that fired, and otherwise the reason the invocation ended. The last call reads the deviations one launch round's attempts record; make it once per `run_id` this invocation launched.

## The printed shape

The report is recorded as entries of fixed kinds (Record the report, below) and printed in the report shape of the `v2-dialogue` skill: the opener, then Built, Needs you, Decided for you and Next, then For the record, each part left out when it is empty. Glimpse reads the stored kinds and `needs_person`, so they stay as the table below gives them; only the printed order and wording follow the skill.

```
<what happened: the milestones committed, or where the invocation stopped and why>
<"Nothing." | 1. <action> 2. <action> …>

Built
- milestone <id>, <its title>: <what landed, in the user's terms> (<sha>)

Needs you
- <what is wrong, then what to do> (task <n>, <note path>)

Decided for you
- <the choice a worker made without asking, and how to reverse it> (task <n>, <note path>)

Next
- <the next command or step>

For the record
- <an informational line> (<ids>)
```

**The opener.** Its first line is the reason the record call stores as `--why`, worded for the user: which milestones committed, or which milestone the invocation stopped at and why. Its second line is "Nothing." when Needs you is empty, and otherwise a numbered list holding one short action per Needs you item, in the same order.

**Built.** One line per milestone committed this invocation: its title from the plan, what its rows built in the user's terms, and its commit's short sha as the trailing reference. An invocation that committed nothing leaves Built out.

**Needs you.** Every recorded entry that needs a person, and each question the run posted that is still unanswered (the `v2-dialogue` skill's rule 5), each with what to do. Each line is reworded from its entry, with the entry's task and path moved to the trailing reference, by its kind:

| `kind` | What it says | What to do |
|---|---|---|
| `parked` | what the task's note says only a person can decide | answer it when the next `/implement-v2 <slug>` asks |
| `failed` | why relaunching stopped | read the note; rerun once what it names is fixed, or change the plan |
| `handover` | the action | do it at its `when`; it is done when its `done_when` holds |
| `no-worker` | no agent can run the task | do it by hand |
| `withheld` | the premise that fails, or the handover not done | fix the premise or do the handover, then rerun |
| `gate` | the gate or visual failure | decide it, as the line says |
| `audit` | a command no rule allowed | check what it changed |
| `out-of-lane` | a path no task held changed | keep or revert it |
| `store-change` | a record written mid-run | confirm or revert it |
| `reconcile` | the problem, the ignored path and its rule, or a worker escalation routed to `needs_human` | fix the note, or add an ignore exception or accept that the file stays local, or act on the escalation |

**Decided for you.** One line per deviation the run's attempts record: what the worker chose without asking and how to reverse it, from its note, with the task and its note path as the trailing reference.

**Next.** `/implement-v2 <slug>` once the parked rows have an answer; the schedule's pick when there is one, and each deferred milestone with `/plan-v2 <slug> --elaborate <id>`; and when every milestone is committed, the close result of [finish.md](finish.md), step 10, "Offer to close the flow": that the flow is closed, or that it was left open, or the close's refusal quoted, with `tomlctl plan close --slug <slug>` as the step that closes it later. A close's warnings follow it, one line each: the review findings still `unverified`, `open` or `scheduled` on the flow, and the backlog claims still `unlinked`, `stalled` or `in-progress` on it, each with its ids, worded as what is left to settle now that the flow is closed. They are printed only, never staged as entries.

**For the record.** Every recorded entry with `needs_person = false`, its ids moved to a trailing reference, save the allowed commands, which print as one line counting them, never one line each: a run not audited, a check a gate covered, each gate exception and visual round the user decided, every request ruling, and each worker escalation that became a replan input or backlog candidate. In local mode, when the flow-store commit was skipped ([finish.md](finish.md), step 10), one line also says the flow's records stayed out of git and no flow-store commit was made; it is printed only, never staged as an entry.

Word each printed line for the user. Name no store field, verb, kind or tier in it: a label of the record, such as `executor` or `covered_by`, becomes what it means.

## Record the report

Before the report is printed, record it in the flow's plan store, so the latest report always describes the latest invocation. When a milestone committed and [finish.md](finish.md), step 10's Next rule ended the invocation there, this ran before that step's flow-store commit and is not repeated here; otherwise it runs here, and stays uncommitted with the rest of the flow's stores.

One call records it, and builds three kinds of line itself from data tomlctl already holds, so you never stage them by hand: `--include audit,handovers,ignored` adds an `audit` entry per command the run's transcripts show, a `handover` entry per undone handover, and a `reconcile` entry per path `plan emit commit-paths` reports `ignored`, for the work and the flow commit alike. What `ignored` builds follows the clone's tracking mode, which `tomlctl flow tracking` prints: `tracked` builds nothing, so the report carries no ignored-path reconcile lines; `local` builds none for a path under the flow directories the local exclude block names and keeps the rest, such as an ignored work file; unset keeps them all. The close asks no tracking question and writes no setting.

The audit reads the transcript directory of every unskipped `implement:<id>` run of the milestone from the file run-milestone.md's launch step kept, `<runs>/transcripts-<run_id>.txt`, so a report names no directory itself, even when the milestone launched more than one run, a relaunch after a replan or a gate fix round. For each run with no kept file, or whose directory is gone, the verb records `run <run_id> not audited: no transcript directory was kept` itself, so no not-audited line is staged by hand. Directories given to the call as `--transcripts` replace the kept ones.

Stage in `<scratch>/implement-<id>-report.toml` only the lines you judge, one row per line: `parked`, `failed`, `no-worker`, `withheld`, `gate`, `out-of-lane`, `store-change`, `request`, and each `reconcile` line that is not an ignored path. Stage an `audit` row only to override the verb's verdict, where [drain.md](drain.md), step 3's "What the run's agents ran" judges a command otherwise, such as a check a row's `detail` names or a narrower gate command naming only the milestone's test files. Name the entry by its `ref`, the `<agent>:<hex>` each built audit entry carries in the call's `recorded` output, rather than by its command text: the row overrides every built entry carrying that ref, keeps the entry's text, and takes `allowed` when `needs_person` is `false`, `breach` otherwise. A `ref` no built entry carries refuses the whole batch, naming the line. When the first record shows a verdict to override, stage the row and record again: the second call replaces the first (below).

```toml
[[record]]
kind = "parked"
task = 12
text = "task 12 (B): Status: parked — the rename needs a decision"
path = "docs/flows/<slug>/notes/run/task-12.md"

[[record]]
kind = "audit"
ref = "agent-a1b2c3:3f9c0b12"
needs_person = false
```

Each kind's stored `text`, the form glimpse shows, and the part its printed line goes under:

| `kind` | Stored `text` | Prints under |
|---|---|---|
| `parked` | `task <n> (<checkpoint>): <the note's Status line>` | Needs you |
| `failed` | `task <n> <ref> (<checkpoint>): <why relaunching stopped>` | Needs you |
| `handover` | `<handover id> from task <n> (<reason>): <action> — when: <when>; done when: <done_when>` | Needs you |
| `no-worker` | `task <n>: executor <tool\|clerk>` | Needs you |
| `withheld` | `task <n>: premise <i> <fails\|broken> — <the claim>`, or `task <n>: handover <id> not done — <action>` | Needs you |
| `gate` | one of the lines below, the visual pass's included | Needs you, or For the record when it needs no person |
| `audit` | `<agent id>: <command> — <allowed\|breach>`, or `run <run_id> not audited: no transcript directory was kept` | Needs you for a breach, For the record otherwise |
| `out-of-lane` | `<path> — <the task whose note accounts for it, or "no task">` | Needs you |
| `store-change` | `task <n>: <field> <old> → <new>, written during run <run_id>` | Needs you |
| `reconcile` | `task <n>: <the problem plan run notes printed>`, or `task <n>: returned done with a failed check: <command>` for a row the drain set failed, or the ignored-path line the verb builds, or `task <n> escalated: <text>` for a worker escalation (`needs_person` true when it went to `needs_human`, false when it became a replan input or backlog candidate) | Needs you, or For the record for an escalation that needs no person |
| `request` | `task <n> <request-id> <p\|c\|w><k> granted\|denied\|needs-user: <reason>` | For the record |

A `gate` entry's `text` is one of:

```
milestone <id> failed after round <n>: <command> — <failed_ids>
milestone <id> timed out twice: <command> — timeout <seconds>
milestone <id> gate round <n> accepted: <commands>; backlog <B-id>
milestone <id> gate round <n>: one more round granted
milestone <id> base failure: <command> <ids>, <fixed|backlogged|waived>
milestone <id> base failure: <command> <ids>, waived; backlog <B-id>
milestone <id> did not run task <n> accept <i>: covered_by <command>
milestone <id> visual round <n> unsound: control <state> passed
milestone <id> visual failed after round <n>: <state> - <capture path>
milestone <id> visual round <r> accepted: <states>; backlog <B-id>
milestone <id> visual round <r>: inspector disagreement on <states>, decided by the user
```

The `request` entries list every item the drain's Granted requests step settled ([drain.md](drain.md), step 5a, by [requests.md](requests.md)), one line per item, granted and denied alike. A request a worker ruled or marked applied itself is not listed there: its command goes in as an `audit` breach, and each path it granted as an `out-of-lane` entry.

`text` is the stored line, without a leading `- `. `task` is the task the line names, left out when it names none. `path` is the run note or file the line names, repo-relative, left out when it names none; an out-of-lane line's path is the path itself. `needs_person = false` goes on a line that only informs: an `allowed` audit row, a run that was not audited, a check a gate covered (`did not run task <n> accept <i>: covered_by <command>`), a visual round the user accepted (`visual round <r> accepted: <states>; backlog <B-id>`, its `<states>` comma-separated and its waiver followed up by that backlog item), each gate exception the user decided, and every `request` line, since the drain has already acted on each ruling. The gate exceptions are a gate round accepted (`gate round <n> accepted: <commands>; backlog <B-id>`, its `<commands>` comma-separated, one line per `[[gate_accept]]` row of kind `accept`), one more round granted (`gate round <n>: one more round granted`, one line per row of kind `extra-round`), a base failure, one line per command of the round's latest run that is a base or partial base failure (`base failure: <command> <ids>, <fixed|backlogged|waived>`, by how the user settled it; a row of kind `base` is reported as `base failure: <command> <ids>, waived; backlog <B-id>`, and never as a gate accepted, since it waives only its ids and commits nothing by itself), and a visual inspector disagreement the user decided (`visual round <r>: inspector disagreement on <states>, decided by the user`). Every other line needs a person and leaves the key out. `--why` is the opener's first line, quoted as one argument:

```bash
tomlctl plan run report --slug <slug> --milestone <id> --why <why> --include audit,handovers,ignored --ndjson <scratch>/implement-<id>-report.toml
```

With no line to stage, leave out `--ndjson`; an invocation with nothing to report still records a report, with no entries or only the built ones. The milestone is the one the opener names. Print the audit, handover and ignored-path lines from the `recorded` entries the call returns, each reworded from its entry as "The printed shape" says: of the audit entries, each breach gets its own line under Needs you and the allowed ones one count under For the record. The store keeps every audit entry, allowed and breach alike; only the printed report folds the allowed ones.

Recording again replaces the report: when the newest report names the same milestone and no `implement:<id>` run started at or after it, the call is a re-record of this invocation and replaces it, printing `replaced: true`, so a corrected report leaves no stale duplicate behind.
