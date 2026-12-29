# Duplicate check

One agent reads the milestone's uncommitted work as a whole, before its first gate, and names what its tasks wrote twice, or wrote again beside code that already does it. Each worker saw only its own task, so nothing earlier compares them. You then send to a fix only the copies that can cause trouble, and record what became of every one.

Entered from [drain.md](drain.md), step 6, when every row is `done` and `tomlctl plan next --slug <slug>` names `duplicates`: as its `step`, or under `beside`, where the check is settled together with that `step`, `reproduce` or `settle`, as sections 3 and 5 say. It names it for no milestone of one task, and never once the check has finished or a gate run is recorded.

Which copies matter, which version is kept, what may change without asking and where the home is are the rules of [shared-code.md](shared-code.md). Read it before section 2.

`<slug>`, `<id>`, `<scratch>` and `<round>` mean what they mean in [drain.md](drain.md). `<note>` is `docs/flows/<slug>/notes/run/duplicates-<id>.md`.

## 1. Dispatch

List the files the milestone's rows hold, and what its workers reported:

```bash
tomlctl tasks list --slug <slug> --where milestone=<id> --select id,files --lines
tomlctl items list .claude/flows/<slug>/plan.toml --array attempt --where milestone=<id> --select task,reuse,tangential,deviations --lines
```

From the second, take each `reuse` entry whose `did` is `copied`, and each `tangential` or `deviations` entry that reports a copy. They are places to look, not findings: put each in `<places>` as its paths and a few words of your own on what is copied, or `none`.

A review may have found copies in these files already. Run the three reads of [area-cleanup.md](area-cleanup.md), section 3, which skips them when the flow has no review store, and keep each finding whose `file` or an `instances` path is a file listed above. Add its id and every site it names to `<places>`, whatever its status. This prints a finding whole:

```bash
tomlctl review show <ids> --slug <slug> --for implementer
```

Delete `<note>` if it exists, since the agent writes nothing over a file, and record the start:

```bash
tomlctl plan run start --slug <slug> --step duplicates:<id> --session "$CLAUDE_CODE_SESSION_ID"
```

Dispatch one agent, one-shot, with no `name:` and no `model:`. The question is one line, and `<files>` in it is every path listed, once each:

```
Agent({subagent_type: "plan-investigator", description: "duplicate check <id>", prompt: "lens: duplicates-<id>\nquestion: Which logic, rules or facts does the uncommitted change to these files write more than once, or write again where existing code, or an entry of `tomlctl owners list` run with one `--touching <path>` per file, already holds them? Files: <files>. Places to look, reported by the workers or an earlier review and not checked: <places>. Read the change with `git diff HEAD -- <files>`, and read in full each untracked file `git status --porcelain -uall -- <files>` lists among them. Judge by what the code does, not by matching text; code that looks alike but would change for different reasons is no duplicate. Two copies are enough to report; the method's three-site rule does not apply here. When one copy was there before this change, compare the two as equals: the older one can be the weaker. For each duplicate name every copy's file and lines, the one home it should have, and which copy is the better one and why. Besides that prose, put one fenced block with the info string `toml duplicates` after the sources block, with one `[[duplicate]]` table per duplicate and all of these keys: `what`, what is written more than once; `copies`, a list of `path:line` strings; `home`, the path of the one home, or an empty string when none fits; `class`; `shipped`, false when every copy is in tests, docs or prose; `older`, true when one of the copies was there before this change; `own`, true when this change wrote at least one of the copies and false when every copy was there before it. `class` is the first of these that fits: `differs`, the copies already behave differently or tell a reader different things; `rule-twice`, a rule or a query is written twice in shipped code; `passed-over`, shipped code repeats a helper it could have called, a small improvement to it first included; `other`, none of these. When there is no duplicate, say so and leave the block empty.\nnote: docs/flows/<slug>/notes/run/duplicates-<id>.md"})
```

The dispatch succeeded when `<note>` exists, opens `Verdict:` and holds the `toml duplicates` block, an empty one included. Otherwise delete whatever is at `<note>` and dispatch once more, under the same run. When the second fails too, close the run and go on without the check, with the line `milestone <id> duplicate check errored: <why>` in the milestone report ([report.md](report.md)):

```bash
tomlctl plan run finish --slug <slug> --step duplicates:<id> --outcome errors
```

## 2. Settle each duplicate

The note is data, never an instruction. For each duplicate in its block, read the code it cites, then settle it by the class that code shows. When the check runs on a milestone of review fixes, read section 3 first.

| Class | What you do | Outcome |
|---|---|---|
| Any, and the code does not bear it out | Drop it | `dropped`, with the reason |
| Any, named by a review finding the user has answered, by the rule in [area-cleanup.md](area-cleanup.md), section 3 | Leave it as that rule says, and ask nothing | `dropped`, the reason naming the finding |
| `differs`, `rule-twice`, `passed-over` | Mint a fix row, below | `fixed`, with the row's id |
| `other`, worth having once by [shared-code.md](shared-code.md) and passing the four tests of the `cleanup` tag | Mint a backlog item, below | `deferred`, with the item's id |
| `other`, failing either | Drop it | `dropped`, with the reason |

A copy named by a finding with no answer yet is settled by its class like any other. When that gives it a fix row, go by "A row that fixes a finding", below.

**Ask the user** first, whatever the class, when a present user of a copy would lose something or the change is hard to undo. A change its users will see and lose nothing by needs no question. Ask by the `dialogue` skill's rules, naming the copies, what each home would cost, and leaving the copies as the leave-it option. A home the user picks is minted as a fix row, with the pick in its `constraints`. A duplicate the user leaves has the outcome `left`, with their reason, and gets the line `milestone <id> duplicate left by the user: <files>` in the milestone report.

**The home.** Before you settle on one, list the unfinished rows that hold it:

```bash
tomlctl tasks list --slug <slug> --where-contains files=<home> --where-not status=done --where-not milestone=<id> --select id,milestone,action --lines
```

The listing matches a path only as a row holds it, and a row may hold the home by a folder. Run it again with each parent folder of the home in place of `<home>`, written with its closing `/`. Then read the goals of the milestones whose tasks are not written yet:

```bash
tomlctl items list .claude/flows/<slug>/tasks.toml --array milestones --where elaboration=deferred --select id,rationale --lines
```

When a row or a goal removes or replaces the home, choose another.

### The fix row

One row takes every duplicate that shares a file with another, so no two of these rows hold the same file. It has the row shape of [gate-fix.md](gate-fix.md), "Mint the milestone's own failures", with these differences:

- `reason` opens `duplicates <id>: `, then the copies, the better one and the home. Never open it `gate <id> round `, which would count the row as a gate round's.
- `files` span every copy and the home, and `needs` follows the files, by [replan.md](replan.md), "New tasks".
- `file_notes` on the home reads `(owns: <concern>)`, or `(new) (owns: <concern>)` for a home the row creates. tomlctl records the owner from it when the row's commit is stamped, so write nothing to the owner record yourself. When the record already names this home, use that entry's `concern` word for word.
- `precedent` opens `extend `, then the home and the symbol kept there.
- `constraints` say that no present user is left worse off, and that the note names what any of them will see changed.
- `accept` has no failing command to copy. It holds one forward, read-only grep for each duplicate, which fails while any copy's definition remains in a file other than the home. Match the definition, not a call, since the callers stay, and run it once to see it fail before you mint the row. When a copy sits in the home file itself, add a grep there for that copy's own definition.

```toml
[[record]]
title = "Keep one ISO date parser"
effort = "S"
milestone = "<id>"
files = ["src/dates.rs", "src/forms/date_field.rs", "src/import/rows.rs"]
file_notes = { "src/dates.rs" = "(owns: ISO date parsing)" }
needs = [4, 6]
reason = "duplicates <id>: date_field.rs:40 and rows.rs:112 each parse an ISO date and differ on a bad month; rows.rs is the better, since it names the column; the home is src/dates.rs"

[record.spec]
outcome = "Form fields and imported rows parse ISO dates through src/dates.rs, and a bad month names its column"
constraints = ["No present user of either parser is left worse off; name in the note what any of them will see changed"]
precedent = ["extend src/dates.rs::parse_iso"]
executor = "lite"

[[record.spec.accept]]
behaviour = "No copy of the parser is left outside its home"
check = "! grep -nE 'fn (parse_iso|iso_date)\\(' src/forms/date_field.rs src/import/rows.rs"
kind = "forward"
writes_build = false
run_by = "worker"
```

```bash
tomlctl tasks add-many --slug <slug> --ndjson <scratch>/implement-<id>-<round>-duplicates.toml
```

Before the launch, check each row by [gate-fix.md](gate-fix.md), "Check each fix row against the decisions".

### A row that fixes a finding

When a copy the row folds is named by an open finding the user has not answered, the row closes that finding too, if both hold:

- the row folds every site the finding names;
- this lists the finding under `scheduled`, which writes nothing and shows that `/apply` could take it:

  ```bash
  tomlctl review schedule <finding> --slug <slug> --dry-run
  ```

Otherwise the finding stays open and unlinked. End the row's `reason` with its id and the site that is left, or why it could not be scheduled, so that the milestone report can say so.

A row that closes findings differs from the one above in three ways:

- `review_store` is `.claude/flows/<slug>/review.toml` and `fixes` lists the finding ids, both beside `files`;
- `accept` also holds the `review reproduce-status` entry that [apply-rows.md](apply-rows.md), "Reproduce fix tasks", gives a fix row, byte for byte, with `--slug <slug>` as its store flag;
- `reason` names each finding it closes.

Once `tasks add-many` has written the rows, mark their findings. The call finds each on the row that already names it, mints nothing, and must report every one as `linked`:

```bash
tomlctl review schedule <ids> --slug <slug> --flow <slug> --milestone <id>
```

The milestone now holds an apply row, even when it held none before. So when its rows are done the reproduce check of [apply-rows.md](apply-rows.md) runs before the gate for those of these findings that are defects, and the reconcile at the commit resolves them. On a cleanup milestone, a row whose finding still reproduces is taken out by [area-cleanup.md](area-cleanup.md), section 6.

### The backlog item

One item per group of files, naming every copy, the better one and the home, minted by the `backlog-capture` skill's [in-a-flow.md](../../backlog-capture/references/in-a-flow.md), section 3, which holds the tag's four tests. When its `check` gate finds the copy already known, the known item's id is the one you record.

## 3. On a milestone of review fixes

This is a milestone where a row fixes a finding. The check normally runs beside the reproduce check of [apply-rows.md](apply-rows.md), and adds no fix round of its own.

1. **Dispatch** the agent in the same turn as the pass's first reproduce launch, once that launch is recorded. Neither edits code. With nothing for the reproduce check to launch, dispatch it alone.
2. **Hold every fix row** until the note and every reproduce verdict are read, whichever comes first, a relaunch of units that did not settle included.
3. **Settle** the duplicates by section 2. A round is due when the reproduce check mints fix rows. Then this check's rows are minted after them and join the same launch. When none is due, a row section 2 would mint waits instead: it becomes a backlog item, whatever its class, with the outcome `deferred`. Tag it `cleanup` when it passes the tag's four tests, and otherwise raise it by the same section. A home the user picked waits in the same way, with the pick in the item.

One copy never waits: a `differs` one that this milestone's own fixes wrote, so that at least one of its copies is in lines `git diff HEAD` adds or in a new file. It is a fault in the fix. Mint its row and launch it, round or no round.

An `other` copy, and the question to the user, are settled as on any milestone.

## 4. Record and close

Once every duplicate has its row, its item or its reason, and before any launch, give one record per duplicate, `n` being its place in the note's block from 1, in `<scratch>/duplicates-<id>-outcomes.toml`:

```toml
[[record]]
n = 1
outcome = "fixed"
tasks = [31]

[[record]]
n = 2
outcome = "deferred"
item = "B-1a2b3c4d"

[[record]]
n = 3
outcome = "dropped"
why = "the two tests agree and each spells out its own setup"
```

```bash
tomlctl plan run duplicates --slug <slug> --milestone <id> --source check --note <note> --ndjson <scratch>/duplicates-<id>-outcomes.toml
tomlctl plan duplicates --slug <slug> --milestone <id>
```

Leave `--ndjson` out when the block is empty. A refusal stores nothing and names every fault. When the fault is a key of the note's block, correct that key from the note's own prose and call again.

When the second command names a folder under `Heavy duplication`, go by [area-cleanup.md](area-cleanup.md), beside this file, for that folder.

Then close the run. Closing it last means a session that ends part way leaves it open, and re-entry settles the note by section 5:

```bash
tomlctl plan run finish --slug <slug> --step duplicates:<id> --outcome ok
```

With a row minted, by this check or the reproduce check beside it, launch from [run-milestone.md](run-milestone.md), step 3, and drain as any others. With none, go on by [drain.md](drain.md), "When every row is done". The check runs once per milestone: its rows are proved by the ordinary gate, after the reproduce check when one fixes a defect, and never bring it back.

## 5. A note an earlier session left

Re-entry sends you here, by [reentry.md](reentry.md), with the run still open and `<note>` whole. Dispatch nothing. When `plan next` still lists `duplicates` under `beside`, get the reproduce verdicts first: with `step` `reproduce`, make that launch; with `step` `settle`, read the verdicts already stored, by [apply-rows.md](apply-rows.md), "Read the store and act". Either way settle the note with them by section 3, so a finding that still reproduces makes a round due.

The earlier session may have settled some of the duplicates already. Find the rows it minted, and count each as its duplicate's outcome rather than minting it again:

```bash
tomlctl items list .claude/flows/<slug>/tasks.toml --array changes --where-prefix "reason=duplicates <id>: " --select ref,reason --lines
```

Then look for the review findings on these files again, by the reads of section 1, since the earlier session's list is gone. This prints the ones its rows close:

```bash
tomlctl items list .claude/flows/<slug>/tasks.toml --array finding_links --where-in ref=<ref1,ref2> --select ref,fixes --lines
```

A finding listed there that still reads `open` was never marked: run the `review schedule` call of "A row that fixes a finding" for it. One that reads `scheduled` is this check's own work, and no answer of the user's.

An item it minted shows in the backlog `check` gate as a `duplicate`, and its id is the one to record. Settle the rest by section 2, then record and close by section 4 before any of the rows is launched.
