# The needs_human report

The report every invocation ends with, and how it is recorded in the plan store. It is step 11 of [finish.md](finish.md); the commit rules it leans on are in that file.

Every invocation ends with this report, whether it stopped on a parked row, a gate, an error or the last milestone, and records it in the plan store before printing it (Record the report, below). Gather the open items first:

```bash
tomlctl plan view --slug <slug> --for digest
tomlctl tasks list --slug <slug> --where status=parked --select id,milestone,title --lines
tomlctl tasks list --slug <slug> --where status=failed --select id,ref,milestone --lines
tomlctl items list .claude/flows/<slug>/plan.toml --array attempt --where milestone=<id> --select task,deviations,provides --lines
```

`open_items.undone_handovers` lists each handover not yet done as `{id, reason, action, when, done_when, source_task}`, from which the record call below builds the handover entries; `open_items.parked_tasks` lists the parked ids. Every `failed` row goes in the report, whichever path ended the invocation: the reason relaunching stopped is the stop rule of [replan.md](replan.md), "Relaunch or stop", when that fired, and otherwise the reason the invocation ended. The last call reads the deviations and `[[provides]]` entries a milestone's attempts record, those of an earlier session's runs included; make it once per milestone this invocation committed or launched. When a task has more than one attempt, use its newest.

## The debrief

The store and the page are two things. The store takes every entry, in the fixed kinds of Record the report, below, which glimpse reads. What you print is a debrief by the `dialogue` skill's Reports section: composed for this run, in your own order, and never a rendering of the entries one by one.

**What to draw on.** Read these before writing:

- the milestones committed this invocation, what their rows built in the user's terms, and each commit's short sha;
- each worker's deviations and its run note: what it chose without asking and how to reverse it. Report the ones the user might have chosen differently; a deviation that only names another route to the same result is left out;
- each `[[provides]]` entry of those attempts with a non-empty `changed`: always said, as the helper or message, what is different for those who use it, and where;
- the size and the duplicate figures of each milestone committed (`tomlctl plan duplicates --slug <slug> --milestone <id>`). Give its `size` in one line, as printed beside the copies, in words such as "+1,240 lines net, 6 new files, 41% of the added lines are tests". Say the duplicate figures when more than two copies in shipped code are the milestone's own, whatever else they show, and otherwise only when they would change what the user thinks: a check that took a large share of the time, many left or deferred, or a folder due for the larger cleanup;
- each review finding a duplicate check's row fixed ([duplicate-check.md](duplicate-check.md), section 2, "A row that fixes a finding"), by its id and what it said: the user had left it unpicked. Name too each finding such a row folded only partly, with the site that is left, or left unlinked for another cause. The rows' reasons hold both: `tomlctl items list .claude/flows/<slug>/tasks.toml --array changes --where-prefix "reason=duplicates <id>: " --select ref,reason --lines`;
- each larger cleanup ([area-cleanup.md](area-cleanup.md)). When it starts: the folder, the number of tasks and how to stop it, which is `tomlctl plan drain --slug <slug> --request --by user` while it runs and saying stop before that. When it ends: what was cleaned and what was taken out, naming each saved patch;
- for each surface the milestone built, from its newest `[[look]]` entry (`tomlctl items list .claude/flows/<slug>/plan.toml --array look --where milestone=<id> --select at,answer,surfaces,backlog --lines`): the critic's word in a sentence, "the critic calls it dull" said in those words, or that no critic read it; anything that landed with a blocker standing, with its backlog item; and each pattern written into the design document, or named because the project has none. A surface that kept its old screen is said too, with any token or shared part nothing uses now;
- how the run went: fix rounds, replans, rows that failed or were respecified, premises that proved false. Several in one area say something about that area, and that is what to report, rather than the rounds;
- what the run raised: backlog items minted, questions, escalations, and anything that bears on a milestone still to come;
- the schedule: what runs next, what waits and on what.

**What must reach the user.** Every recorded entry that needs a person, and each question the run posted that is still unanswered. Word each as the problem and what to do, and merge those that share a cause:

| `kind` | What it says | What to do |
|---|---|---|
| `parked` | what the task's note says only a person can decide | answer it now, or when the next `/implement <slug>` asks |
| `failed` | why relaunching stopped | read the note; rerun once what it names is fixed, or change the plan |
| `handover` | the action, when it is due (below) | do it; it is done when its `done_when` holds |
| `no-worker` | no agent can run the task | do it by hand |
| `withheld` | the premise that fails, or the handover not done | fix the premise or do the handover, then rerun |
| `gate` | the gate or visual failure, or a finished look still to take | decide it, as the line says; a look is shown again by the next `/implement <slug>` |
| `audit` | a command no rule allowed | check what it changed |
| `out-of-lane` | a path no task held changed | keep or revert it |
| `store-change` | a record written mid-run | confirm or revert it |
| `reconcile` | the problem, the ignored path and its rule, or a worker escalation routed to `needs_human` | fix the note, or add an ignore exception or accept that the file stays local, or act on the escalation |

**Handovers.** A handover is a step for later until its `when` has come. Print one when:

- its `when` has been reached, which you judge from the milestones committed and the handovers done;
- it blocks a row of a milestone that could otherwise run; or
- this invocation finished the flow's last milestone, or leaves nothing the engine can run: then list every one still undone.

Otherwise leave it out, and do not count it either. The record call stores them all whichever you print, so glimpse still lists them.

**What an entry with `needs_person = false` is for.** It is the record, not news. Leave it out unless it changes what the user should think of the result: a gate or visual round accepted with failures, a surface landed with a blocker standing, a base failure waived, a duplicate check that errored, and a run that could not be audited always do; a granted request, an allowed command or a check another gate covered almost never does. A check nothing ran is always reported.

**What comes next.** Say what the next step is and why: the schedule's pick, the answer that would free a parked row, or `/plan <slug> --elaborate <id>` for a deferred milestone. Where this run makes you doubt a later milestone, say so and what you would do instead; changing it stays the user's call. Name `/plan <slug> --elaborate <id>` too for each milestone a checkpoint sent back for reshaping or added.

**A checkpoint offer with no answer** belongs here: one held because other work could run, or one the user dismissed. Read `tomlctl plan checkpoint --slug <slug>` once more, since a later milestone may have changed what it would cover, and judge it by [checkpoint.md](checkpoint.md), section 1. Make the offer with its reason, what it would cover and your recommendation, and say that a yes here starts it. It is recorded nowhere, so it is never a staged line, and one already declined is not made again. A checkpoint that stopped part way is said too, with what stopped it and that `/implement <slug>` resumes it. When one finished, say what it changed in the rest of the flow, and name each pick that could not be applied with the reason.

**The end of the flow.** When every milestone is committed or dropped, say whether the flow was closed, left open or refused, quoting a refusal, with `tomlctl plan close --slug <slug>` as what closes it later, by [finish.md](finish.md), step 10, "Offer to close the flow". A close's warnings are work still to settle and are always said, with their ids: the review findings still `unverified`, `open` or `scheduled` on the flow, and the backlog claims still `unlinked`, `stalled` or `in-progress` on it. They are printed only, never staged as entries. In local mode, when the first milestone of the flow commits, say that the flow's records stay out of git; later reports leave it out.

Word it all for the user: a label of the record, such as `executor` or `covered_by`, becomes what it means.

## Record the report

Before the report is printed, record it in the flow's plan store, so the latest report always describes the latest invocation. When a milestone committed and [finish.md](finish.md), step 10's Next rule ended the invocation there, this ran before that step's flow-store commit and is not repeated here; when a checkpoint's pass ended it, this ran before the checkpoint's own commit ([checkpoint.md](checkpoint.md), step 5). A milestone that returns to a checkpoint's pass records no report. Otherwise it runs here, and stays uncommitted with the rest of the flow's stores.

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

Each kind's stored `text`, the form glimpse shows, and whether it needs a person:

| `kind` | Stored `text` | Needs a person |
|---|---|---|
| `parked` | `task <n> (<milestone>): <the note's Status line>` | Yes |
| `failed` | `task <n> <ref> (<milestone>): <why relaunching stopped>` | Yes |
| `handover` | `<handover id> from task <n> (<reason>): <action> — when: <when>; done when: <done_when>` | Yes |
| `no-worker` | `task <n>: executor <tool\|clerk>` | Yes |
| `withheld` | `task <n>: premise <i> <fails\|broken> — <the claim>`, or `task <n>: handover <id> not done — <action>` | Yes |
| `gate` | one of the lines below, the visual pass's and the finished look's included | Yes, unless the line only informs |
| `audit` | `<agent id>: <command> — <allowed\|breach>`, or `run <run_id> not audited: no transcript directory was kept` | A breach does |
| `out-of-lane` | `<path> — <the task whose note accounts for it, or "no task">` | Yes |
| `store-change` | `task <n>: <field> <old> → <new>, written during run <run_id>` | Yes |
| `reconcile` | `task <n>: <the problem plan run notes printed>`, or `task <n>: returned done with a failed check: <command>` for a row the drain set failed, or the ignored-path line the verb builds, or `task <n> escalated: <text>` for a worker escalation (`needs_person` true when it went to `needs_human`, false when it became a replan input or backlog candidate) | Yes, unless it is an escalation that needs none |
| `request` | `task <n> <request-id> <p\|c\|w><k> granted\|denied\|needs-user: <reason>` | No |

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
milestone <id> surface <surface> landed with a blocker: <blockers>; backlog <B-id>
milestone <id> finished look pending: <surfaces>
milestone <id> finished look not possible: <surface> has no capture - <what the capture command said>
milestone <id> duplicate check errored: <why>
milestone <id> duplicate left by the user: <files>
milestone <id> cleanup task <n> taken out: <why>; patch <path>; backlog <B-id>
```

The `request` entries list every item the drain's Granted requests step settled ([drain.md](drain.md), step 5a, by [requests.md](requests.md)), one line per item, granted and denied alike. A request a worker ruled or marked applied itself is not listed there: its command goes in as an `audit` breach, and each path it granted as an `out-of-lane` entry.

`text` is the stored line, without a leading `- `. `task` is the task the line names, left out when it names none. `path` is the run note or file the line names, repo-relative, left out when it names none; an out-of-lane line's path is the path itself. `needs_person = false` goes on a line that only informs: an `allowed` audit row, a run that was not audited, a check a gate covered (`did not run task <n> accept <i>: covered_by <command>`), a visual round the user accepted (`visual round <r> accepted: <states>; backlog <B-id>`, its `<states>` comma-separated and its waiver followed up by that backlog item), a surface the user landed with a blocker standing (`surface <surface> landed with a blocker: <blockers>; backlog <B-id>`), each gate exception the user decided, both `duplicate` lines (`duplicate check errored: <why>` and `duplicate left by the user: <files>`, its `<files>` comma-separated), a cleanup task taken out (`cleanup task <n> taken out: <why>; patch <path>; backlog <B-id>`, without `; patch <path>` when there was nothing to save), and every `request` line, since the drain has already acted on each ruling. The gate exceptions are a gate round accepted (`gate round <n> accepted: <commands>; backlog <B-id>`, its `<commands>` comma-separated, one line per `[[gate_accept]]` row of kind `accept`), one more round granted (`gate round <n>: one more round granted`, one line per row of kind `extra-round`), a base failure, one line per command of the round's latest run that is a base or partial base failure (`base failure: <command> <ids>, <fixed|backlogged|waived>`, by how the user settled it; a row of kind `base` is reported as `base failure: <command> <ids>, waived; backlog <B-id>`, and never as a gate accepted, since it waives only its ids and commits nothing by itself), and a visual inspector disagreement the user decided (`visual round <r>: inspector disagreement on <states>, decided by the user`). Every other line needs a person and leaves the key out. `--why` is one line saying which milestones committed, or which milestone the invocation stopped at and why, quoted as one argument:

```bash
tomlctl plan run report --slug <slug> --milestone <id> --why <why> --include audit,handovers,ignored --ndjson <scratch>/implement-<id>-report.toml
```

With no line to stage, leave out `--ndjson`; an invocation with nothing to report still records a report, with no entries or only the built ones. The milestone is the one `--why` names. Take the audit breaches, the due handovers and the ignored paths for the debrief from the `recorded` entries the call returns, by "The debrief" above. The store keeps every entry, allowed commands and later handovers included.

Recording again replaces the report: when the newest report names the same milestone and no `implement:<id>` run started at or after it, the call is a re-record of this invocation and replaces it, printing `replaced: true`, so a corrected report leaves no stale duplicate behind.
