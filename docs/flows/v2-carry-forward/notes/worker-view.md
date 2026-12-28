Verdict: The view tells a worker nothing about a running task (`tomlctl/src/plan/view/usable.rs:108` keeps only `done` rows) and lists finished tasks and owners almost unfiltered, of which recorded workers used about 2%; filter both by file kind and shared words, add up to five unfinished neighbours from the store at launch, and build nothing that updates a worker mid-run.

```toml sources
read_at = "396e04bf75f017702c2bc12bc04cfa5622af8fca"
dirty = []

[[source]]
path = "tomlctl/src/plan/view/usable.rs"
line = 108
claim = "Finished beside this task lists only done rows of the same milestone, with no cap on their number; line 23 caps owner files at 40"

[[source]]
path = "tomlctl/src/plan/view.rs"
line = 925
claim = "the separate Owners list under the row holds the entries touching the row's files"

[[source]]
path = "tomlctl/src/concern_owners.rs"
line = 113
claim = "near orders the other owners by folder only, never by what the task is about"

[[source]]
path = "claude/workflows/implement-milestone.js"
line = 397
claim = "siblings holds the files of pending and in-flight tasks, computed when the pool hands the task over"

[[source]]
path = "claude/agents/plan-worker-deep.md"
line = 34
claim = "a worker reads its view at step 2 and marks its row in-progress only at step 6 (line 38)"

[[source]]
path = "claude/agents/plan-worker-deep.md"
line = 114
claim = "every worker makes the task check after its last edit, the one later call all workers share"

[[source]]
path = "claude/skills/tomlctl/references/plan.md"
line = 337
claim = "the documented content of the worker view"

[[source]]
path = "tomlctl/src/agents/guard.rs"
line = 44
claim = "the hook already on each worker's Bash calls returns only a deny decision"

[[source]]
path = ".claude/flows/reuse-before-copy/plan.toml"
claim = "111 duplicates recorded by milestone checks, 110 of them with an older copy"

[[source]]
path = ".claude/flows/reuse-before-copy/tasks.toml"
claim = "the rows, outcomes and owns notes used to cost a list of running tasks; 55 of 248 tasks carry an owns note"

[[source]]
url = "https://code.claude.com/docs/en/hooks"
claim = "a PreToolUse or PostToolUse hook can add text to the agent's context through additionalContext"
```

## Answer

- **Running tasks today:** file names only, in the prompt's `siblings:` line. In `reuse-before-copy`, 38% of those names belonged to a task really running.
- **Finished tasks and owners today:** needs in full (first eight), every `done` row of the milestone that built something, and up to 40 owner files ordered by folder.
- **Used** (206 workers of `reuse-before-copy` whose view had the section; mean 6.7 KB of a 19.7 KB view):

| Part | Mean size | Used, of entries named nowhere else in the view |
|---|---|---|
| Built by the tasks waited on | 0.8 KB | 41 of 537 (8%) |
| Finished beside this task | 3.0 KB | 58 of 3,406 (2%) |
| Recorded owners nearby | 2.9 KB | 54 of 4,438 files opened (1%), 3 in a reuse record |

- **Rule:** keep needs whole. Of finished neighbours, keep those of the task's file kind and top folder: a full line when it shares telling words with the task, else the name alone under its file. Cut nearby owners to the five best matches plus the listing command. Leave the **Owners** list as it is.
- **Running tasks, at launch:** the title and outcome of the five unfinished rows of the milestone closest in words, about 1.4 KB, no waiting, one more list in the view.
- **As a task goes on:** possible at the task check or through a hook, but not worth it on this evidence: 1 of 111 recorded duplicates had no older copy.

## Findings

- **Library/API or file**: `tomlctl/src/plan/view/usable.rs:103` `beside_lines`, `:124` `owner_lines`
- **Source**: the views as printed in the recorded worker sessions of `reuse-before-copy` (250 workers, 206 with the section), matched against each worker's later tool calls, edits and `[[reuse]]` records
- **Evidence-grade**: medium
- **Finding**: The two unfiltered lists are 87% of the section and were hardly used; needs and the **Owners** list earned their place.
- **Details**: Of 409 reuse records, the thing found was in the task's own files in 223, elsewhere in the plan's text in 80, in the **Owners** list in 39, with a need in 28, with a finished neighbour in 3, and in the nearby owners in 1 (10 came from the worker's own search, 25 named no path). A nearby owner was opened 1.2% of the time, against 0.4% for owners the view did not list. 31 of the 206 views passed the inline output limit and had to be read from a file; 20 of those would have fitted without the two lists.
- **Counter**: "Used" means a symbol named in a later edit or reuse record, or an owner file named in a later call, so an entry that only stopped a worker from writing something is missed. Sources were assigned in the order given, by file name, which favours the earlier ones.
- **Impact on plan / report**: Trimming pays for the running-task list. `owner_lines` in `usable.rs` and `near` in `concern_owners.rs` change together, with the wording in `plan.md` and `owners.md`.

- **Library/API or file**: `tomlctl/src/concern_owners.rs:113` `near`; `tomlctl/src/plan/view/usable.rs:103` `beside_lines`
- **Source**: candidate rules replayed over the same 206 views; shared words weighted by how rare they are among the tasks
- **Evidence-grade**: medium
- **Finding**: File kind plus shared words is the best rule tried; nearness of folders, which orders the owners today, is a poor one.
- **Details**: For finished neighbours, the same folder keeps 24% of the used entries. The same top folder and file kind keeps 98% but drops only 12% of the text. Full lines for word matches and bare names for the rest names the same 98% in 44% of the bytes (median 1.9 KB to 0.6 KB, largest 18.5 KB to 8.3 KB). A hard cut to the ten best would lose 57% of the used entries, so shorten rather than drop. For nearby owners no rule did well: the five best keep 31% of the opened files in 15% of the entries.
- **Counter**: The thresholds were tried on the flow they are judged by, whose work was mostly moving code to shared helpers; a feature flow may differ.
- **Impact on plan / report**: Estimated section size after the change, the running-task list included: about 4 KB, from 6.7 KB. If owner entries come to name functions, measure the owner rule again.

- **Library/API or file**: `tomlctl/src/plan/view/usable.rs:108`; `claude/agents/plan-worker-deep.md:34` and `:38`
- **Source**: session times of the same 250 workers, and of 173 workers in a private project's flow; `tasks.toml`
- **Evidence-grade**: high
- **Finding**: A running-task list must be built from every unfinished row of the milestone, not from rows marked `in-progress`.
- **Details**: When a worker read its view, only 455 of 894 tasks running beside it were marked `in-progress`, and 83 of 299 in the private project, because the mark comes four steps after the read. Title plus the first 200 characters of the outcome, with any `(owns: ...)` note, is about 290 bytes a task. A median of 3 tasks ran beside a worker, 11 at the 90th percentile, so an uncapped list costs 0.8 to 3.3 KB. Ranked by shared words, the five closest rows included a task from the overlapping pair in 15 of the 23 duplicates described below.
- **Counter**: The 15 of 23 takes the better of the two directions and any pair, so one given worker would see its neighbour less often. A planned outcome is also not what the neighbour ends up writing.
- **Impact on plan / report**: Leave out rows this one waits on or that wait on it. Say "planned" beside each entry, since the store does not know which have started.

- **Library/API or file**: `claude/workflows/implement-milestone.js:397` `siblingFiles`
- **Source**: the prompts and first tool calls of the same workers
- **Evidence-grade**: high
- **Finding**: The prompt is the wrong place for news of other tasks; the view is read later and is fresher.
- **Details**: The prompt is written when the pool hands a task over. 111 of 250 workers then waited over a minute for a slot, the 90th percentile 14 minutes and the longest 36. The line held 14,070 file names over the flow, 5,304 of them held by a running task, at a mean of 1.7 KB.
- **Counter**: The wide list is deliberate: it lets a worker recognise a failure caused by a task that starts later.
- **Impact on plan / report**: Leave `siblings:` alone and add the new list to the view only; no Workflow change is needed.

- **Library/API or file**: `.claude/flows/reuse-before-copy/plan.toml` `[[duplicates]]`; `claude/agents/plan-worker-deep.md:114`
- **Source**: the stored duplicates and a private project's duplicate notes, matched to which tasks edited the files and when; https://code.claude.com/docs/en/hooks through Context7 (2026-12-28)
- **Evidence-grade**: medium
- **Finding**: Telling a worker about its neighbours as it goes on would prevent few copies, so no mid-run channel is justified yet.
- **Details**: In `reuse-before-copy`, 23 of 111 duplicates touched files that two overlapping tasks had edited, which is the ceiling; only 1 had no older copy. In the private project it was 12 of 77 findings. The options, cheapest first:

  | Way | Tokens | Waiting | Moving parts |
  |---|---|---|---|
  | The task check also prints what neighbours finished since the view was read | median about 110, 90th percentile 340, for the 89 of 250 workers it would reach | none | a recorded view time; arrives after the edits, so acting on it is rework |
  | The worker reads the view again before writing a helper | about 5,000 a time, less with a flag for that part alone | none | a worker rule; 1.2 neighbours had finished by the first edit |
  | A hook adds each finish to the worker's context | as the first row, sooner | none | a second duty for the guard hook, state per worker, both worker bodies; not probed here |
  | A worker announces a helper before writing it | not measured | none, or a wait if others must answer | a new verb, a record and a rule every worker must follow |

- **Counter**: Wrong if the checks mark `older` too freely, or miss copies between new code; the ceiling of 23 in 111 would then be nearer the truth. Token figures assume four bytes a token.
- **Impact on plan / report**: S4 can be met by the launch list alone. If copies between tasks that ran together still appear after three feature milestones, add the task-check line first.

Coverage: read in full `usable.rs`; in part `view.rs`, `concern_owners.rs`, `implement-milestone.js`, `guard.rs`, `schema_duplicates.rs`, the worker body, `plan.md`, and the earlier notes `worker-knowledge.md` and `join-pool.md`. Measured 1,167 recorded worker sessions over eleven flows for view size and overlap; only `reuse-before-copy` has views with the section, so every usage figure is from that one flow. No build or test was run. Ruled out: narrowing `siblings:` (deliberate), and listing only `in-progress` rows (misses half).
Searched: Context7 `/websites/code_claude`, one query on hook context and subagent hooks (2026-12-28, no page date shown). The size limit on hook context was not found.
