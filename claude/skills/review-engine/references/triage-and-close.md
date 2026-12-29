# Triage and close — stages 6 to 8

After the last wave has resolved and its digest shows no unverified id, the orchestrator audits a sample of verdicts, presents the run to the user, applies the user's dispositions, and closes the run. Pass `--scope <scope>` in place of `--slug <slug>` for a flow-less store in every command below.

Stage the user's prose and your own rationales with the Write tool, in the run directory's `payloads/` subdirectory, and pass them through the `--<flag>-file` twins (`--dismiss-file`, `--defer-file`, `--trigger-file`, `--reopen-file`, `--park-file`, `--resolve-file`, `--addressed-file`, `--answer-file`, `--fix-file`, `--rationale-file`, `--incomplete-file`). Never quote user text into a shell argument.

## Stage 6 — Audit

The audit is the outside check on the verifiers and checkers; its overturns are what calibration learns from, so it is never skipped and never widened into a re-review.

**The sample.** Read it from the final digest:

```bash
tomlctl review digest --run <run> --slug <slug>
```

- every REFUTED critical defect;
- every contested finding;
- the digest's `audit_sample`, chosen by position in store order: two standing defects (CONFIRMED or PLAUSIBLE by the verdict of the verifier, the panel or the checker, by the majority of its seats for a panel), two REFUTED non-critical defects, and two checker-decided cleanup rows, one of them from a sweeper cell when there is one. Each REFUTED slot the run cannot fill takes one more standing defect by the same rule, so a run with no refutations still samples four standing defects.

Take the indexed rows exactly as the digest lists them. Choosing your own replacements turns a sample into a selection.

**The projection.** Read the whole sample in one call:

```bash
tomlctl review show <ids, comma-separated> --slug <slug> --for audit
```

The audit projection is the verifier projection plus every verdict on each row and the five lines either side of each cited `file:line`, so you adjudicate without opening files. Open a file only when the excerpt cannot settle the row, and then only at the cited range.

**Judging a row.** Ask one question per row: does the recorded verdict follow from its citation?

- A CONFIRMED defect is overturned when its citation does not show the `failure_scenario` happening, or shows documented intent the verifier missed.
- A REFUTED defect is overturned when its citation does not defeat the `failure_scenario` — the refutation rests on an uncited claim, the wrong line, or a path the trigger never takes.
- A checked cleanup row is overturned when its `old` text is not at the anchor, the edit leaves `file`, `target_file`, `instances` and `fix_files`, or a symbol called dead is referenced.
- A contested finding is settled for whichever verdict its citations support.

**Recording.** Every sampled row gets an audit verdict, upheld or overturned, so `review stats` can measure the verifiers against a denominator. The verdict is your call on the finding itself: `confirmed` when it stands, `refuted` when it does not. Upholding a CONFIRMED or PLAUSIBLE defect, or a checker's confirm, is `confirmed`; upholding a refutation is `refuted`; an overturn is the opposite call. Use `confirmed` or `refuted` only. An audit `plausible` reads as a confirm in the overturn count while saying the audit could not decide, so the count would be measured against a call nobody made; when the excerpt and the cited range leave a row undecided, it is upheld only if its recorded verdict follows from its citation, and overturned otherwise.

Write the whole sample as one NDJSON batch with the Write tool, one row per sampled id, each with its own citation and a one-line rationale:

```json
{"finding": "F7", "verdict": "confirmed", "by": "audit", "citation": "src/merge.rs:88", "rationale": "Upheld: merge.rs:88 truncates the batch at CHUNK, as the failure_scenario says."}
{"finding": "F11", "verdict": "confirmed", "by": "audit", "citation": "src/render.rs:66", "rationale": "Overturned: the refutation cites render.rs:40, but the empty section is emitted at render.rs:66, which the trigger reaches."}
```

```bash
tomlctl review verdict --slug <slug> --ndjson <run-dir>/payloads/audit.ndjson
```

Read the output's `refused` list and fix each refused row before going on. Then record the sample on the run: `sampled` is the batch's row count and `overturned` the rows whose call differs from the recorded one:

```bash
tomlctl review run update <run> --slug <slug> --set-json 'audit={"sampled":<n>,"overturned":<m>}'
```

Run `review resolve --run <run>` again when any overturned row carries a `same_as`, then re-read the digest before stage 7.

## Stage 7 — Triage

**The report.** Write it to the run directory:

```bash
tomlctl review report --run <run> --slug <slug> --out <run-dir>/report.md
```

It prints the path and a counts line. Do not read the report back; it is for the user.

**What to present.** One message by the `dialogue` skill's Reports section, then the triage pickers below, back to back. Ids go only as trailing references in parentheses, and no store field, verb or tier is named in the prose. Open with what the run found and what it says about the work as a whole: where the problems cluster, what is sound, and what you would do. The user picks from this message, so it must hold:

- the standing defects and cleanup, the findings offered for apply, grouped by what they would change (a file, a behaviour, a plan record), each by its summary with its id trailing; minor cleanup of one kind can share a line that carries all its ids;
- each item the pickers will ask about, so no picker meets the user cold:
  - the blocked findings, grouped by what they lack in the order of the handling below, each by summary and what it lacks (its `blocked_*` detail), with the handling its group gets;
  - the deferred proposals, each with its age, the overdue ones marked as needing a disposition before the run can close;
  - the advisory items from the digest, each with your recommendation and a one-line reason;
  - the run's open escalations, each by its text with its id (`<cell>:<n>`) trailing, from the digest or the report, with whether you recommend fixing it;
- each contested finding the run settled without the user, with your audit outcome and how to reverse it (reopen it by picking Other). Refuted findings need no more than a count;
- the report path, and that advisory left untriaged is parked at the close (stage 8).

Read the blocked findings from the store rather than the run, since a block an earlier run left open is still the user's to answer:

```bash
tomlctl review list --slug <slug> --status open --blocked-on any
```

Read the deferred proposals from the final digest's `proposals`: each row carries the `proposal` note's path, `proposal_at`, its `age` (runs of the family started since the deferral) and `overdue`, set at an age of 3.

**Blocked findings.** A blocked finding cannot be fixed as written; what happens to it depends on what it lacks. Every route below is the user's to take: you never answer a decision, pick the `plan` route, park a blocked finding or send it to the backlog on your own recommendation.

- **`decision`** — ask every decision finding together, in the pickers after the presentation: one question per finding, up to four questions per call, the calls back to back, each naming the finding's summary and what it lacks and offering its `blocked_options` as the options, your recommendation first, with what each option would change in its description when they differ in content, and "Leave it blocked" as the leave-it option while the call has room for it. A finding with more than four `blocked_options` is asked in plain chat instead, one per turn, quoting every option, and the pick is recorded as the option's text. Stage each answer — the picked option's text, or the user's note when they wrote one, at most 800 characters — in `<run-dir>/payloads/answer-<id>.md`, and record it:

  ```bash
  tomlctl review triage F2 --slug <slug> --answer-file <run-dir>/payloads/answer-F2.md --expect-status open
  ```

  The answer clears the block and leaves the finding `open` and fixable, with the answer bound to its fix task when it is scheduled, so it can be picked under `apply` in the same triage. A question the user leaves unanswered records nothing, and the finding stays blocked for the next run.
- **`evidence`** — offer it for apply. `/apply` schedules it as a settle task, whose worker investigates and returns a proposal or a refutation in a note; it is not fixed in that round. A finding that already carries a `proposal` has had its settle round and is listed with the deferred proposals instead.
- **`measurement`** and **`alternatives`** — list them as waiting for trials. Nothing runs them yet, and `/apply` refuses them; they stay `open` and blocked.
- **`design`** — offer the `plan` route: it names `/plan` with the finding as the work to plan, so the plan starts from the store's record of it rather than a copy. Only the user picks it.

**Deferred proposals.** A proposal deferred at an earlier settle stays `open` and blocked while it ages. List each one with its age and the path of its note. An overdue one must be given a disposition before `review run finish`, which refuses while any is overdue, `--incomplete-file` included: `accept` or `refute` through `review settle`, or any `review triage` disposition that moves it off `open`. Recommend one, as for advisory; the user decides.

**Advisory recommendations.** Each recommendation is advice; the user decides. Recommend one of:

- **park** — the default. The item stays in the store, shows in later runs' `PRIOR` and in `review list --kind advisory`, and costs nothing now.
- **backlog** — only when the item is a concrete, argued direction that `backlog-capture`'s minting bar would accept: not a hunch, not an unargued direction, not something another store already owns.
- **convert** — when adopting it needs no decision after all, and you can write the concrete `edit` or `fix` now.
- **dismiss** — when the item restates a settled decision with no new evidence, or its `adoption_cost` plainly outweighs its `rationale`.

A `challenge` item names the decision it challenges; recommend parking it unless the rationale carries evidence the decision did not have.

**The pickers.** Ask the triage through `AskUserQuestion`, by the `dialogue` skill's question rule: up to four questions per call, the calls back to back right after the presentation, each option's label short and its description carrying the reason you would stage for it, so the pick is the reason and no reason is asked for a second time. The staged reason is the picked label, or its description when the reason sits there, or the user's note when they wrote one. Ask, in this order:

1. **Apply.** One question over the findings offered for apply: "Apply all offered (Recommended)", "Apply the defects only" when the run has both defects and cleanup, and "Leave them for now", ending "or pick Other and name the ids". Settle-task findings blocked on `evidence` count as offered. Ask it after the decision questions when any decision finding could become fixable.
2. **Decision findings**, one question each, as the handling above says.
3. **Deferred proposals**, one question each: "Accept the fix" with the proposal's fix shown in chat before the question, "Refute it" with the proposal's own citation in its description, and "Leave it for now", the recommended one first. An overdue proposal's leave-it keeps the run open, as the gate below says.
4. **Advisory**, one question each: "Park it", "Send to backlog", "Convert to a fix" and "Dismiss it", your recommendation first and only the ones that apply to the item, each description the one-line reason for that disposition, and the edit or fix for convert shown in chat before the question. When more than four items are recommended for parking, ask them as one question instead, "Park all N (Recommended)" against "Decide each", and ask each item only on "Decide each".
5. **Escalations**, one question each: "Fix it", "Capture to backlog" and "Leave it", your recommendation first.
6. **Design-blocked findings**, one question each: "Plan it with /plan" and "Leave it blocked".

Contested and refuted findings are not asked; the user reopens one by picking Other on any question and saying so. A reopen, an `addressed` hand fix, or any disposition the user writes under Other maps to its calls through the table below.

**The gate.** Dispositions are the user's. Ask the pickers and wait for the answers: an instruction to proceed autonomously, or not to ask questions, does not cover this step, because a disposition decides what is applied, sent to the backlog or dropped. A dismissed or empty answer (a headless session, or one auto-resolved on inactivity) takes no disposition: stage 8 parks the untriaged advisory, records no decision answer and no apply pick, leaves every blocked finding as it is, hands nothing to apply, and the close summary says triage is pending. When a deferred proposal is overdue, the run cannot finish without a disposition: leave it open, skip stage 8's step 5, and name the overdue ids in the close summary as what the next session must answer.

### The mapping

This table is the orchestrator's own, mapping each pick, or a disposition the user wrote under Other, to `review triage` calls, or `review settle` for a deferred proposal. It is never shown to the user. `<reason>` is the staged reason the pickers above define. `--expect-status` is the status the row had when you presented it (`open` for an untriaged row; the row's current status for a `reopen`); a row that moved in the meantime lands under `skipped_stale` and is reported back rather than forced.

| Pick | Calls |
|---|---|
| `dismiss F3 — <reason>` | stage `<reason>`; `review triage F3 --dismiss-file <path> --expect-status open` |
| `defer F3 — <reason> — <trigger>` | stage both; `review triage F3 --defer-file <reason path> --trigger-file <trigger path> --expect-status open` |
| `reopen F3 — <reason>` | stage `<reason>`; `review triage F3 --reopen-file <path> --expect-status <its current status>` |
| `park F7 — <reason>` | stage `<reason>`; `review triage F7 --park-file <path> --expect-status open` |
| `backlog F7,F9` | stage 8's backlog hand-off, then one `review triage <id> --backlog-ref <B-id> --expect-status open` per id |
| `convert F8` | write the replacement row (below); `review triage F8 --convert cleanup\|defect --ndjson <path> --expect-status open` |
| `fix C52:1` | an escalation the user picked "Fix it" for: write the finding row the escalation text supports (a defect or cleanup with `blocked_on` `evidence` and `blocked_missing` the escalation's why) to `<run-dir>/payloads/escalation-C52-1.ndjson`; `review escalation fix C52:1 --ndjson <path>`; then verify the minted finding with the one-row dispatch of `agent-waves.md` before handing it to apply |
| `addressed F4 — <what changed>` | plan family only, for a finding the author fixed by hand: stage `<what changed>`; `review triage F4 --addressed-file <path> --expect-status open`, adding `--targets <targets>` when the hand edit changed records other than the finding's own `target`. The row becomes `resolved` with its `addressed` targets, which the re-check covers; `--addressed <text>` is the inline twin, never used for user prose |
| `answer F2 — <answer>` | stage `<answer>`; `review triage F2 --answer-file <path> --expect-status open`, for a finding blocked on `decision` |
| `accept F6 — <fix>` | stage the proposal's fix, the text shown for "Accept the fix", or the user's note when they wrote one, never the picked label; `review settle F6 --accept --tier user --fix-file <path>`, for a deferred proposal |
| `refute F6 — <citation>` | `review settle F6 --refute --citation '<file:line>'`, for a deferred proposal |
| `plan F5` | stage 8's plan hand-off names `/plan` for the finding blocked on `design`; no `review triage` call |
| `apply F1,F4` / `apply all` | stage 8's step 3: `review triage F1,F4 --picks --run <run>`, one call per run the picks belong to, `apply all` expanded to the ids offered for apply; then step 4's hand-off |

Every call takes the store flag. Several ids sharing one disposition and one reason go in one call (`review triage F3,F4 --dismiss-file …`); a `backlog-ref` is per id, because each pick gets its own backlog item.

For example, a dismissal whose reason you staged:

```bash
tomlctl review triage F3 --slug <slug> --dismiss-file <run-dir>/payloads/dismiss-F3.md --expect-status open
```

**Convert.** Write the replacement as one JSON object with the Write tool to `<run-dir>/payloads/convert-<id>.ndjson`: the concrete `edit` (with `direction`, `old`, `effort` and any `target_file`) for `cleanup`, or, for a change across several files, a cleanup that also carries `instances` and `fix_files` (`old` being only the text at the anchor), so it converts as a cleanup and not as a defect a verifier would refute; or the `fix`, `failure_scenario`, `severity`, `effort`, `counter`, `grade` and `evidence` for `defect` (and `line` when the advisory has none), anchored at the advisory's `file`, `line` and `symbol`. Leave `summary` out so it defaults from the advisory's own, and keep every field you do write within the caps `tomlctl review schema finding --kind <kind>` prints for the kind you convert to, since the verb refuses an over-cap row before it writes. Leave `lens` out and it defaults to the advisory's own; given, it must be a concern of the advisory's cell, as `review add` requires of every row: a `contrarian` advisory converts under `contrarian`, never under a lens its cell did not run. The verb mints the new finding with an `orchestrator` verdict and marks the advisory `converted`. Read what it prints: when the new finding is minted `unverified`, verify it with a one-row dispatch per `agent-waves.md` before handing it to apply.

**Convert after the run finished.** An advisory parked in an earlier run and revisited later belongs to a finished run, which cannot verify a replacement, so a plain `--convert` on it is refused. Convert it into the run you have open: add `--run <open run>`, which must be of the advisory's family. The replacement is minted `unverified` in that run, routed under its depth, and that run cannot finish until the replacement is verified, so verify it in the same run's waves. With no open run, leave the advisory parked and convert it at the next run.

## Stage 8 — Close

In this order.

**1. Park the untriaged advisory.** Every advisory the digest still lists as untriaged is parked with one staged reason, `untriaged at the close of <run>`:

```bash
tomlctl review triage <ids, comma-separated> --slug <slug> --park-file <run-dir>/payloads/park-untriaged.md --expect-status open
```

**2. Backlog and plan picks.** Only for ids the user picked for the backlog or for planning, and escalations picked "Capture to backlog"; the orchestrator never sends an item to the backlog or to planning on its own recommendation.

A `plan` pick writes nothing. Name `/plan` with the finding as the work to plan: `/plan <finding summary> — planned from tomlctl review show <id> --slug <slug> --for implementer` (or `--scope <scope>`), so the plan's brief reads the finding and its `blocked_contract` from the store. Do not start it; the user runs it. The finding stays `open` and blocked on `design`, and shows in the next run's opening listing until the planned work resolves it.

For `backlog` picks, invoke the `backlog-capture` skill now — not earlier in the run — and follow it as the only writer. Read the rows it captures from:

```bash
tomlctl review show <ids, comma-separated> --slug <slug> --for backlog
```

Mint each row with the skill's verdicts and fields, not a restatement of them here. Run the skill's check-then-add gate per row. Record each minted or matched backlog id with `review triage <id> --backlog-ref <B-id> --expect-status open`. A row the gate reports as a duplicate of an existing item takes that item's id; a row the gate refuses to mint is reported back to the user and stays parked.

**3. Apply picks.** Record the user's apply picks on the run, where `/apply` reads them when the user runs it with no ids. "Apply all offered" expands to the explicit ids the triage offered for apply, "Apply the defects only" to the offered defects, and an Other answer to the ids it names; record those ids, never the words. The picks are recorded per run, a finding belonging to its own `run` and to each run in its `seen_in`: every pick this run holds goes under this run, and each other pick under the newest run that holds it, one call per run with that run named:

```bash
tomlctl review triage F1,F4 --slug <slug> --picks --run <run>
```

Each call replaces that run's earlier picks. A pick outside the named run is refused, naming its runs; move it to the run the refusal names. Leave-it, a dismissed question and an empty answer record nothing. Keep the recorded ids, and the runs they went to, for step 4. Which findings schedule, settle, hold back or are refused is the schedule rule's, owned by `tomlctl review schedule` in the `tomlctl` skill's `references/review-apply.md`; do not restate it. Before naming the picks, preview them with the verb itself, which writes nothing and needs no flow or milestone:

```bash
tomlctl review schedule <picked-ids> --slug <slug> --dry-run
tomlctl review schedule --all --slug <slug> --dry-run
```

Use `--scope <scope>` in place of `--slug <slug>` for a flow-less store, and the second form only when the user asked under Other for the whole store. Report its `refused` and `held` rows with their reasons, and its `settle` rows as settle tasks rather than fixes, so the user is not surprised when `/apply` runs. A decision answered at this triage is no longer blocked, so run the preview after recording the answers.

`--all` is not scoped to this run or this family: it takes the store's open code and perf findings alike, earlier runs' included, so a `/review` and an `/optimise` run on the same store share one selection. It is never what "Apply all offered" means, and it records no picks. When the user asks under Other for every open finding in the store, list the open defects and cleanup, show the user that whole list, and name `--all` only once they confirm it:

```bash
tomlctl review list --slug <slug> --status open --kind defect
tomlctl review list --slug <slug> --status open --kind cleanup
```

Glimpse does not read the review store. A picked finding shows there once `/apply` has scheduled it, as its fix task in the flow's task graph; a finding left `open`, parked or deferred does not appear in glimpse at all, and `review list` and the report are where to see it.

The plan family never hands off to apply: `plan-flow.md`'s tiered apply through `review apply` takes this step's place, with its re-probes and re-check run, and `plan-flow.md` then owns the rest of the close. Every status write the apply makes lands before step 5. `review run finish` refuses while an id is unverified, so finish after those writes, never before.

**4. Apply hand-off.** Name `/apply` with the store. With no ids and no `--all` it applies the newest triaged run's picks, so when step 3 recorded every pick under this run and step 5 will finish this run, name it bare: `/apply <slug>` for a flow-bound store, `/apply --scope <scope>` for a flow-less one. A bare run reads the newest finished run's picks, so when step 5 is skipped for an overdue proposal, or the finish is refused and left, the run stays unfinished: name the explicit ids as well. When the picks span runs, name the explicit ids instead, `/apply <slug> F1,F4` or `/apply --scope <scope> F1,F4`, since a bare run reads only the newest run's picks; and `--all` in place of the ids only when the user confirmed the whole store. Name only ids the user picked, never ones you recommended. Do not start it; the user runs it, except when the close was called from a checkpoint: then return to the checkpoint with the picks recorded and the ids, and do not name `/apply` as the user's next step, since the checkpoint runs it. `/apply` stops at its dirty-files check while a file a fix would edit holds uncommitted edits, which is every such file when the review covered uncommitted work. Run `git status --porcelain -- <paths>` over the `files` of the `tasks` rows step 3's preview printed, and when it prints a path, say beside the command that those paths must be committed first. It schedules the picks as fix tasks in a flow — the reviewed flow when its plan is approved, a new flow for a flow-less store — and a finding is `resolved` only once its fix task passes the milestone's gates and is committed.

**5. Finish the run.** Record the run's agent total first, as the engine's stage 4 defines it, so it includes any verifier dispatched after a convert:

```bash
tomlctl review run update <run> --slug <slug> --set-json agents=<total>
tomlctl review run finish <run> --slug <slug>
```

It stamps `finished` and computes `counts`. It refuses while any finding is `unverified`, any `same_as` is unresolved, an unselected matched concern or unsliced scope file lacks a waiver, or any cell of the run is unsealed, and while a deferred proposal of the run's family is overdue; the refusal names each. Fix the cause — a mop-up dispatch, `review resolve`, a waiver, the user's disposition of the overdue proposal — and finish again. Finish with `--incomplete-file <path>` only when a gap cannot be closed in this run, with the staged reason naming each open id or gap and why; it does not cover an overdue proposal.

After a code review of a flow with a plan, see whether its duplication findings make a folder due for a larger cleanup. The verb counts finished runs only, so read it after the finish:

```bash
tomlctl plan duplicates --slug <slug>
```

A folder under `Heavy duplication` goes in the close summary. The review starts nothing: `/implement` surveys the folder at the flow's next pick. A closed flow has no next pick: when `tomlctl get .claude/flows/<slug>/context.toml status` reads "complete", nothing surveys the folder.

**6. Refresh the report.** Re-run `review report --out` to the same path so the file carries the dispositions and counts.

**7. Close summary.** Print it by the `dialogue` skill's Reports section, ids only as trailing references and no store field, verb or tier named in the prose. The user has just made the picks, so do not read them back in full: say what they add up to and what happens now. It must hold:

- the one command to run next, `/apply` or `/plan` (none when called from a checkpoint, which continues itself), with the paths step 4 named that must be committed first;
- any pick the schedule rule will refuse, with why;
- what is still unanswered: overdue proposals, and that triage is pending when the answers were dismissed or empty;
- what was settled without the user and how to reverse it: untriaged advisory parked at this close, audit overturns, a deep map launched without confirmation, and a substrate fallback if one happened;
- any `skipped_stale` row, since a decision the user made did not land;
- each folder step 5 found due. On an open flow, say that the flow surveys it for copies at its next pick, or before its close when nothing is left to pick, and cleans it up in a short milestone of its own. On a closed flow, say only that the folder holds many copies and name `/review --copies <folder>` as the way to list them.

Draw on the rest where it helps: decisions answered, proposals settled, what went to the backlog, the report path.

Then ask about each unhandled escalation: every entry of a wave index's `escalations` that you did not turn into a follow-up cell and the triage did not ask about — out of budget, or anchored outside the scope and not a `ripple` row — named by its text with cell trailing. Ask them as one question, "Capture them to backlog" against "Drop them", ending "or pick Other and name the ones to keep". Capture only the ones the user picks, through `backlog-capture`'s check-then-add gate as in step 2; the rest are dropped with the run.
