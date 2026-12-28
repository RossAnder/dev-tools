Verdict: Every kind but failed approaches is stored as a record, yet elaboration is told to read none of the run's own (`claude/skills/plan-engine/references/elaborate.md:129-141`); three slim `items list` reads and one backlog lookup, about 5k to 8k tokens for a whole flow, would hand it what it needs, with no new store or verb.

```toml sources
read_at = "396e04bf75f017702c2bc12bc04cfa5622af8fca"
dirty = []

[[source]]
path = "claude/skills/plan-engine/references/elaborate.md"
line = 129
claim = "what an elaboration reads: goal, defer reason, brief, notes, rows with their worker views, code at HEAD, drift"

[[source]]
path = "claude/skills/plan-engine/references/elaborate.md"
line = 234
claim = "elaboration promotes the backlog items its rows close, and looks none up"

[[source]]
path = "claude/skills/plan-engine/references/open-and-challenge.md"
line = 91
claim = "the backlog lookup by path belongs to Open, and runs again before Write"

[[source]]
path = "tomlctl/src/plan/view/usable.rs"
line = 40
claim = "the worker view prints what needed tasks built and what finished tasks of the same milestone offer, never deviations"

[[source]]
path = "tomlctl/src/plan/view.rs"
line = 724
claim = "a decision bound to one task reaches a later task in full when that task was the last to hold a shared file"

[[source]]
path = "tomlctl/src/plan/schema.rs"
line = 541
claim = "the fields an attempt stores; there is none for an approach that failed"

[[source]]
path = "claude/agents/plan-worker-deep.md"
line = 128
claim = "a relaunched worker reads the earlier attempt's note, then replaces it"

[[source]]
path = "claude/skills/implement-engine/references/drain.md"
line = 65
claim = "the drain reads a note's prose only for a task not done, or with a deviation or handover"

[[source]]
path = "claude/skills/implement-engine/references/replan.md"
line = 16
claim = "a deviation re-specs a pending task that assumed the means the worker left"

[[source]]
path = "claude/skills/implement-engine/references/questions.md"
line = 99
claim = "a worker's answered question is bound to its own task id alone"

[[source]]
path = "claude/skills/implement-engine/references/requests.md"
line = 121
claim = "a granted change is written to the requesting task's own spec"

[[source]]
path = "claude/skills/implement-engine/references/finish-reentry.md"
line = 62
claim = "sources are promoted into docs/references, which later agents read first"

[[source]]
path = "claude/skills/implement-engine/references/checkpoint.md"
line = 96
claim = "the checkpoint weighs what the run taught, and names no record to read it from"

[[source]]
path = ".claude/flows/reuse-before-copy/plan.toml"
claim = "250 attempts, 20 requests and 37 decisions, counted with tomlctl items list"

[[source]]
path = ".claude/flows/ui-design-path/plan.toml"
claim = "48 attempts, 4 requests and 27 decisions, counted the same way"

[[source]]
path = "docs/flows/v2-verify-early/notes/postmortem-digest.md"
claim = "rows W1, W6, C1 and C2: the parks, unread deviations, unread backlog and what an elaboration read"
```

## Answer

| What a run teaches | Recorded in | Task beside it | Later task | Later milestone's planning |
|---|---|---|---|---|
| Built for others | note and attempt, `provides` | once finished | when it `needs` the builder, or by owner entry | only through its rows' `needs` and owners |
| Departures | note and attempt, `deviations` | no | no, unless the drain re-specs it | no |
| Failed approaches | prose; a `parked` or `failed` attempt's one-line summary | no | only the same task, relaunched | no |
| Granted or denied requests | `request`; the asker's spec | no | no | no |
| The user's answers | `decision`, or a later row's constraint | through a shared file | the same | only those its rows' files reach |
| Outside facts | attempt, then `docs/references/` | no | yes | yes, by the source rule |
| Open debts | attempt, then the backlog | no | no | only if someone put it in the milestone's goal |

- **What cost something:** a denied request (a second park, then a night's stall), a look decision (a failed fix task and two more decisions), open debts (a gate fix round, and copies grown by about 1,500 lines). Departures cost little that the records show.
- **Smallest reading:** once per planning session: departures (`what` only), decisions, requests with parked or failed attempts, and open backlog items on the files ahead. Open a note only where a line bears on the work.

## Findings

- **Library/API or file**: `claude/skills/plan-engine/references/elaborate.md:129-141`, "Read what the milestone stands on"
- **Source**: the section in full; `rg` for `attempt`, `run note` and `notes/run` over `claude/skills/plan-engine`, whose only run-note hits are fan-out excludes, picture paths and commit lists
- **Evidence-grade**: high
- **Finding**: No planning step is told to read attempts, requests or the decisions made during a run.
- **Details**: It does run the worker view of each deferred row. That view prints the summary, `provides` and note path of up to 8 needed tasks, plus owners near the row's files (`usable.rs:21-62`). So part of "what was built" already arrives. The "Finished beside this task" list stops at the row's own milestone (`usable.rs:109`).
- **Counter**: Wrong if planners read these unprompted. In the post-mortem flow one of three elaborations knew them, because it ran in the session that had run the milestone before.
- **Impact on plan / report**: S2 needs a reading step in this section. The brief's "no planning step reads them" is slightly too strong for `provides`.

- **Library/API or file**: `[[request]]` and `parked` attempts in a flow's `plan.toml`
- **Source**: a private project's closed flow, `items list --array request` and `--array attempt --where-in status=parked,failed`
- **Evidence-grade**: high
- **Finding**: A denied request that parked one task was planned again into the next milestone and parked a second task.
- **Details**: The same write to the same file was denied to both tasks, in consecutive milestones, and both attempt summaries name it. The second waited about six hours overnight for an answer. All parked and failed attempts of that flow are 3 lines, and there are none in the other flow of that project or in `reuse-before-copy`.
- **Counter**: The fault itself is fixed, since a worker can now ask for that write, so this exact loss cannot recur. The stall was mostly the user being asleep.
- **Impact on plan / report**: The cheapest reading with the largest recorded loss. Include denied items, not only granted ones.

- **Library/API or file**: `tomlctl/src/plan/view.rs:708-756`, `decision_reach` and `bind_names`
- **Source**: the code; the decisions of four flows; the post-mortem's planning report
- **Evidence-grade**: high for the code, medium for the cause of the loss
- **Finding**: Answers travel further than the brief says, but only by file, and a planner is never shown the new ones as a list.
- **Details**: An answer bound to one task reaches a later task in full when that task was the last to hold a file they share, and otherwise as a one-line pointer. Workers asked one question in four flows, so most answers are checkpoint, triage or gate picks. In the post-mortem flow a layout decision made during a run was bound to a page file. A later milestone's picture contradicted it, which cost a failed fix task and two more decisions. In the running private flow one pick binds nothing, so no view shows it, while another was bound to two tasks of a later milestone and does reach them.
- **Counter**: That layout decision was bound to a file the later task ended up holding, so its view may have shown it. If so, the loss was in reading, not in reach. The records do not settle which.
- **Impact on plan / report**: List decisions by id and text for the planner. When an answer is recorded, bind it to the later rows it bears on as well as to the asker.

- **Library/API or file**: `[[attempt]].deviations`, `tomlctl/src/plan/schema.rs:569`
- **Source**: attempts of four flows; the 87 departures of the running private flow's feature milestones, read one by one against its 9 unplanned tasks
- **Evidence-grade**: medium
- **Finding**: Departures are the largest unread record, and about one in seven bears on work still to be planned.
- **Details**: The four flows hold 636 departures. By my reading about 12 of the 87 bear on the tasks left. One example is a rule that refuses a statement line with no quantity or price, where a later task must post lines that may have neither. Others record slips of procedure or choices with no later effect. In that flow two tasks planned upfront were also out of date when they ran: a migration number was taken, and a read they were to write already existed. The workers absorbed both.
- **Counter**: The code at HEAD shows most of these to a planner who opens the right file, and I found no fix round traced to an unread departure alone. The count of 12 is one reader's judgement.
- **Impact on plan / report**: Read `what` first, and `why` or the note only for a line that bears. This is worth doing at its price, but it is not where the recorded losses were.

- **Library/API or file**: `claude/skills/plan-engine/references/elaborate.md:234`, "Backlog items"
- **Source**: the section; `open-and-challenge.md:88-91`; `postmortem-digest.md` row C1; backlog item B-3f8c15df
- **Evidence-grade**: high
- **Finding**: Open debts have a good store and a lookup, but elaboration never runs the lookup.
- **Details**: In the post-mortem flow 13, 6 and 18 open items sat on the files of three elaborated milestones. One later repeated a recorded capture fault 13 minutes after it was filed. Another met a recorded test-matcher question as a gate fix round, and another added about 1,500 lines to files a debt had named as copies. The opposite case is `reuse-before-copy`: seven tasks needed corrected checks, the lesson became B-3f8c15df, the user picked it at the checkpoint for the next milestone's goal, and it is now a rule for planners and cold readers.
- **Counter**: Wrong if the checkpoint's own lookup covers this. It searches the ground just finished, not the files of the milestones ahead.
- **Impact on plan / report**: S1 and S2 share one step: the Open lookup, run over the files of the milestones being planned.

- **Library/API or file**: `tomlctl items list` over a flow's `plan.toml` (tomlctl as installed on 2026-12-28)
- **Source**: the commands below, run and measured with `wc -c`
- **Evidence-grade**: high
- **Finding**: The reading exists today as three commands and one lookup, small enough to run once for every milestone left.
- **Details**: Sizes in bytes, for all milestones unless said:

  | Read | Running private flow | `reuse-before-copy` |
  |---|---|---|
  | Departures, `what` only | 15,202 (10,828 for feature milestones) | 16,810 |
  | Departures, `what` and `why` | 34,954 | 37,200 |
  | Decisions, id and text | under 9,264 | 9,218 |
  | Requests, item and ruling | about 3,200 | 8,088 |
  | `provides`: symbol, path, `changed` | 0 | 50,827 |

  ```bash
  tomlctl items list .claude/flows/<slug>/plan.toml --array attempt --where-has deviations --select task,deviations.*.what --lines
  tomlctl items list .claude/flows/<slug>/plan.toml --array decision --select id,decision,provenance --lines
  tomlctl items list .claude/flows/<slug>/plan.toml --array request --select id,milestone,task,changes.*.what,changes.*.ruling,writes.*.path,writes.*.ruling --lines
  tomlctl items list .claude/flows/<slug>/plan.toml --array attempt --where-in status=parked,failed --select task,milestone,status,summary --lines
  tomlctl backlog list --touching <path> --where-in status=open,promoted,parked --template '{id} [{status}/{need}] {kind} {area}: {summary}'
  ```

  The first four came to about 28 KB and 34 KB, or roughly 7k and 8.5k tokens at four bytes a token. Limiting departures to feature milestones brings the private flow to about 6k. The backlog lookup adds little: three of the private flow's paths gave under 1 KB.
- **Counter**: `provides` must stay out of the bulk read, since it triples it; the rows' worker views and the owner record carry that part. Repeating `--where-contains files_touched=` means "and", so filtering by several files at once would need a new option.
- **Impact on plan / report**: Fits S14, since it adds text to read but no agent, stop or verb. It should run once before the joint look of S10, not once per milestone. The same list would tell the checkpoint what "what the run taught" means (`checkpoint.md:96`).

- **Library/API or file**: `[[attempt]].provides` in a flow built before that field existed
- **Source**: `items list --array attempt --where-has provides` on the running private flow
- **Evidence-grade**: high
- **Finding**: The flow chosen as this plan's first test holds no `provides` entries, so its planning must learn what was built from owners, files and code.
- **Details**: All 173 of its attempts lack the field, which `reuse-before-copy` added afterwards. Its worker views do print summaries, owned concerns and files of needed tasks. In `reuse-before-copy` the field is well filled: 146 entries in its largest milestone alone.
- **Counter**: None of this applies to a flow started from now on.
- **Impact on plan / report**: That first test cannot show whether reading `provides` helps.

- **Library/API or file**: `[[attempt]].sources`, promoted by `claude/skills/implement-engine/references/finish-reentry.md:62`
- **Source**: attempts of four flows
- **Evidence-grade**: high
- **Finding**: Outside facts already reach every later reader and need no work.
- **Details**: 5 sources were recorded over 613 attempts in the four flows. The route into `docs/references/` is read by workers, investigators and elaboration.
- **Counter**: Wrong if workers settle outside values without recording them, which these stores cannot show.
- **Impact on plan / report**: No change.

Coverage: read `elaborate.md` to line 230 and by search after that; `drain.md` from line 60; `questions.md`, `checkpoint.md`, `usable.rs` whole; most of `replan.md`, `requests.md` and the deep worker body; the worker and decision parts of `view.rs`. Counted attempts, requests, decisions and changes of four flows, two of them a private project's, and read the machine-local post-mortem reports on planning, workers and backlog in part, not whole. The losses of the post-mortem flow come from those reports; I checked its denied requests, parked attempts and decision binds against its stores, and not its gate rounds or line counts. No build or test was run. Ruled out: an elaborated design that broke a lint rule, and one that repeated an existing mechanism, since the code held both facts and no run record did; and a new digest verb, since existing commands print the reading.
