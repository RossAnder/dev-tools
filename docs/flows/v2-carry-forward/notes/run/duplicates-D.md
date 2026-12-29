Verdict: ten duplicates, four of which already differ: what makes a premise verdict stale (claude/skills/implement-engine/references/drain.md:84), when the premise step runs (claude/skills/implement-engine/SKILL.md:57), which milestones are the work left (claude/skills/plan-engine/references/rest-of-flow.md:11), and which backlog picks a cleanup round takes (claude/commands/backlog.md:119); the reported three-step move to the backlog is written once

```toml sources
read_at = "cd6a206b7f149c29dea9141930ed46fe6f20da03"
dirty = ["claude/commands/backlog.md", "claude/skills/apply-engine/SKILL.md", "claude/skills/dialogue/SKILL.md", "claude/skills/implement-engine/SKILL.md", "claude/skills/implement-engine/references/apply-rows.md", "claude/skills/implement-engine/references/checkpoint.md", "claude/skills/implement-engine/references/cleanup.md", "claude/skills/implement-engine/references/drain.md", "claude/skills/implement-engine/references/finish-reentry.md", "claude/skills/implement-engine/references/replan.md", "claude/skills/implement-engine/references/run-milestone.md", "claude/skills/plan-engine/references/approve.md", "claude/skills/plan-engine/references/elaborate.md", "claude/skills/plan-engine/references/open-and-challenge.md", "claude/skills/plan-engine/references/rest-of-flow.md", "claude/skills/review-engine/references/plan-flow-after.md"]

[[source]]
path = "claude/skills/tomlctl/references/plan-probes.md"
line = 145
claim = "The digest a premise verdict stands on covers every tracked file and every untracked, unignored one outside the flow stores."

[[source]]
path = "tomlctl/src/plan/probes.rs"
line = 224
claim = "premises_to_run compares each verdict's tree with one digest of the whole tree, so one changed file makes every checkable premise due."

[[source]]
path = "claude/skills/implement-engine/references/drain.md"
line = 84
claim = "Says the next launch runs again a premise whose files changed."

[[source]]
path = "claude/skills/implement-engine/references/apply-rows.md"
line = 35
claim = "Says a premise is run again once a file it was checked against has changed."

[[source]]
path = "claude/skills/implement-engine/SKILL.md"
line = 57
claim = "Skips the premise step when plan next names a later step, whatever milestone plan next names."

[[source]]
path = "claude/skills/implement-engine/references/run-milestone.md"
line = 177
claim = "Runs the premise step when plan next names premises, or when its milestone is not the one being run."

[[source]]
path = "claude/skills/implement-engine/references/reentry.md"
line = 23
claim = "Sends step launch through section 3 whenever the dispatch set has premises."

[[source]]
path = "claude/skills/plan-engine/references/rest-of-flow.md"
line = 11
claim = "Defines the work left by the schedule's state and the support words; lines 48 and 73 hold the send-back and drop steps."

[[source]]
path = "tomlctl/src/plan/checkpoint.rs"
line = 568
claim = "WorkLeft::of defines the work left by the rows' statuses, and its comment says why the schedule's state is not enough."

[[source]]
path = "claude/skills/tomlctl/references/plan-next.md"
line = 88
claim = "Documents the definition the verb uses for `changed`."

[[source]]
path = "tomlctl/src/tasks/milestones.rs"
line = 257
claim = "A milestone with a parked row can read `parked`, which rest-of-flow.md does not leave out."

[[source]]
path = "claude/skills/implement-engine/references/cleanup.md"
line = 20
claim = "A pick has to be ready and clear by the first and fourth tests; one that falls short is not taken."

[[source]]
path = "claude/skills/apply-engine/SKILL.md"
line = 278
claim = "The backlog batch writes the same entry test for its items."

[[source]]
path = "claude/skills/implement-engine/references/finish-reentry.md"
line = 55
claim = "Writes the same entry test for work the user wants addressed now."

[[source]]
path = "claude/commands/backlog.md"
line = 119
claim = "Says a group promoted to an open flow is worked through by its cleanup round, with no condition."

[[source]]
path = "claude/skills/plan-engine/references/approve.md"
line = 47
claim = "The listing, the reason small reviews are left out, and the test for a spent re-check."

[[source]]
path = "claude/skills/review-engine/references/plan-flow-after.md"
line = 18
claim = "The same listing, reason and test, from the review engine's side."

[[source]]
path = "claude/skills/plan-engine/references/elaborate.md"
line = 17
claim = "The send-back command and what its reason is for."

[[source]]
path = "claude/skills/tomlctl/references/plan-milestone.md"
line = 102
claim = "The recorded owner of taking a milestone out of a flow: refusals, reopened items, warnings and plan_refs."

[[source]]
path = "claude/skills/implement-engine/references/area-cleanup.md"
line = 173
claim = "Repeats what the drop reopened and what to reopen by hand."

[[source]]
path = "claude/skills/dialogue/SKILL.md"
line = 34
claim = "The new general rule that answers add, nothing is dropped unasked, and an aside is a note."

[[source]]
path = "claude/skills/plan-engine/references/open-and-challenge.md"
line = 81
claim = "The interview states the same rule, and again at lines 87 and 91."

[[source]]
path = "claude/skills/implement-engine/references/replan.md"
line = 180
claim = "The limit of three small debts a milestone, also given at line 22 and in drain.md line 70."

[[source]]
path = "claude/skills/implement-engine/references/checkpoint.md"
line = 64
claim = "Explains where a forced lens stands in the order of admission."

[[source]]
path = "claude/skills/review-engine/references/compose.md"
line = 38
claim = "The full order in which the proposal admits lenses under the ceiling."
```

```toml duplicates
[[duplicate]]
what = "which change to the tree makes a recorded premise verdict stale"
copies = ["claude/skills/implement-engine/references/drain.md:84", "claude/skills/implement-engine/references/apply-rows.md:35", "claude/skills/tomlctl/references/plan-probes.md:145"]
home = "claude/skills/tomlctl/references/plan-probes.md"
class = "differs"
shipped = false
older = true
own = true

[[duplicate]]
what = "when the premise step of a milestone is run and when it is passed over"
copies = ["claude/skills/implement-engine/references/run-milestone.md:177", "claude/skills/implement-engine/SKILL.md:57", "claude/skills/implement-engine/references/reentry.md:23"]
home = "claude/skills/implement-engine/references/run-milestone.md"
class = "differs"
shipped = false
older = true
own = true

[[duplicate]]
what = "which milestones count as the work left, on which nothing has begun"
copies = ["claude/skills/plan-engine/references/rest-of-flow.md:11", "tomlctl/src/plan/checkpoint.rs:568", "claude/skills/tomlctl/references/plan-next.md:88"]
home = "tomlctl/src/plan/checkpoint.rs"
class = "differs"
shipped = true
older = true
own = true

[[duplicate]]
what = "which backlog items the user picked may go into a cleanup milestone"
copies = ["claude/skills/implement-engine/references/cleanup.md:20", "claude/skills/apply-engine/SKILL.md:278", "claude/skills/implement-engine/references/finish-reentry.md:55", "claude/commands/backlog.md:119"]
home = "claude/skills/implement-engine/references/cleanup.md"
class = "differs"
shipped = false
older = false
own = true

[[duplicate]]
what = "finding the review of the plan among its runs, why a small review is left out, and whether the one re-check is spent"
copies = ["claude/skills/plan-engine/references/approve.md:47", "claude/skills/review-engine/references/plan-flow-after.md:18"]
home = "claude/skills/plan-engine/references/approve.md"
class = "other"
shipped = false
older = true
own = true

[[duplicate]]
what = "the command that sends a milestone back, what its reason is for, and changing its goal on the same verb"
copies = ["claude/skills/plan-engine/references/rest-of-flow.md:48", "claude/skills/plan-engine/references/elaborate.md:17"]
home = "claude/skills/plan-engine/references/elaborate.md"
class = "other"
shipped = false
older = true
own = true

[[duplicate]]
what = "when dropping a milestone is refused, and what to do with its plan_refs, reopened and warnings"
copies = ["claude/skills/plan-engine/references/rest-of-flow.md:73", "claude/skills/implement-engine/references/area-cleanup.md:173", "claude/skills/tomlctl/references/plan-milestone.md:102"]
home = "claude/skills/tomlctl/references/plan-milestone.md"
class = "other"
shipped = false
older = true
own = true

[[duplicate]]
what = "an answer adds to the request, nothing is dropped unasked, and an aside is a note until the user says it belongs"
copies = ["claude/skills/dialogue/SKILL.md:34", "claude/skills/plan-engine/references/open-and-challenge.md:81", "claude/skills/plan-engine/references/open-and-challenge.md:87", "claude/skills/plan-engine/references/open-and-challenge.md:91"]
home = "claude/skills/dialogue/SKILL.md"
class = "other"
shipped = false
older = false
own = true

[[duplicate]]
what = "the limit of three small debts a milestone"
copies = ["claude/skills/implement-engine/references/replan.md:180", "claude/skills/implement-engine/references/replan.md:22", "claude/skills/implement-engine/references/drain.md:70"]
home = "claude/skills/implement-engine/references/replan.md"
class = "other"
shipped = false
older = false
own = true

[[duplicate]]
what = "where a forced lens stands in the order lenses are admitted under the cell ceiling"
copies = ["claude/skills/implement-engine/references/checkpoint.md:64", "claude/skills/review-engine/references/compose.md:38"]
home = "claude/skills/review-engine/references/compose.md"
class = "other"
shipped = false
older = true
own = true
```

## Answer

Four differ, and six agree today. The copy named first is the better one, and unless said otherwise it sits in the home.

1. **Stale premise**: `plan-probes.md:145` matches the code, where any changed file makes every premise due. `drain.md:84` and `apply-rows.md:35` say only a premise's own files count.
2. **When the premise step runs**: `run-milestone.md:177`, which covers `plan next` naming another milestone. `SKILL.md:57` skips the step then, and `reentry.md:23` still goes by whether premises exist.
3. **Work left**: `checkpoint.rs:568` (`WorkLeft::of`), which reads the rows. `rest-of-flow.md:11` reads the schedule's state, so it can count a milestone whose changes the verb never lists.
4. **Picks for a cleanup milestone**: `cleanup.md:20`. `apply-engine/SKILL.md:278` and `finish-reentry.md:55` repeat its test, and `backlog.md:119` promises the round with no test.
5. **Re-check spent**: `approve.md:47-50`, whose test can be applied to the listing as printed; `plan-flow-after.md:15-21` can keep the refusal and point there.
6. **Send back**: `elaborate.md:13-20`, which has the conditions and what follows; `rest-of-flow.md:48-54` can point to it.
7. **Drop**: `plan-milestone.md:102-115`, the recorded owner and the fullest; `rest-of-flow.md:73` and `area-cleanup.md:171-173` can keep only their own next steps.
8. **Answers add**: `dialogue/SKILL.md:34`, loaded by every carrier; `open-and-challenge.md:81-91` can keep where an aside is written and the point-by-point read-back.
9. **Three debts**: `replan.md:180`, which says how to count; the number can go from `replan.md:22` and `drain.md:70`.
10. **Forced lens**: `compose.md:38`, the whole order; `checkpoint.md:64` can point to it.

The place reported to you is settled: the three steps stand only at `rest-of-flow.md:75-79`, and `approve.md:119` links there.

- **Library/API or file**: claude/skills/implement-engine/references/drain.md:84, "Committed drift"
- **Source**: `premises_to_run`, tomlctl/src/plan/probes.rs:224; `content_digest`, tomlctl/src/gate/run_list.rs:472; plan-probes.md:145
- **Evidence-grade**: high
- **Finding**: two pages say a premise is rerun when its own files change; the verb makes every checkable premise due when any file outside the flow stores changes.
- **Details**: The verdict's `tree` is one digest of the whole tree, compared for equality. A reader of `drain.md` or `apply-rows.md` would expect most verdicts to stand after a commit elsewhere. `drain.md` also says the launch does the rerun, while `run-milestone.md` section 3 does it and `plan emit launch-args` only refuses.
- **Counter**: Wrong if a verdict stored a digest per premise; `premises_to_run` reads one `content_digest(root)` for all.
- **Instances**: drain.md:84, apply-rows.md:35; sweep `premises? .*(re-?run|run again|every launch|changed since)` over claude/; complete for that wording
- **Impact on plan / report**: reword both to "any changed file", or link to plan-probes.md.

- **Library/API or file**: claude/skills/implement-engine/SKILL.md:57, the Premises row
- **Source**: SKILL.md:57 against run-milestone.md:177 and reentry.md:23
- **Evidence-grade**: high
- **Finding**: the step table passes over the premise step in a case where the procedure runs it.
- **Details**: With `--milestone <id>`, `plan next` can name another milestone at a later step. The table then says skip, and run-milestone.md says run. The harm is small, since `plan emit launch-args` refuses while a premise needs a run.
- **Counter**: Wrong if `plan next` always named the milestone given to `--milestone`; it takes only `--slug`.
- **Impact on plan / report**: add the milestone condition to the table row, and point reentry.md:23 at section 3's own test.

- **Library/API or file**: claude/skills/plan-engine/references/rest-of-flow.md:11, "The work left"
- **Source**: tomlctl/src/plan/checkpoint.rs:568 (`WorkLeft::of`) and :47 (`PASS_SUPPORT`); tomlctl/src/tasks/milestones.rs:235-257
- **Evidence-grade**: medium
- **Finding**: the page and the verb pick the milestones left by different tests.
- **Details**: The verb leaves out a milestone with any row not `pending` or `deferred`. The page leaves out only the states `started`, `unstamped` and `elaborating`, so a milestone that reads `parked` or `held` with work behind it is in the account while its changes are never in `changed`. The better fix is for `plan checkpoint` to print the ids, so the page need not define them.
- **Counter**: Weakened if a milestone with work behind it always reads `started`; the comment on `WorkLeft::of` says `held` is given to such a one too. I read this and did not run it.
- **Impact on plan / report**: a fix in tomlctl touches checkpoint.rs, plan-next.md and rest-of-flow.md together.

- **Library/API or file**: claude/commands/backlog.md:119
- **Source**: cleanup.md:20, apply-engine/SKILL.md:278-280, finish-reentry.md:55
- **Evidence-grade**: high
- **Finding**: the sweep says a promoted group is worked through by the cleanup round, but the round takes only picks that are ready and clear by the first and fourth tests.
- **Details**: The sweep limits its batch offer to small, clear fixes, but not its promote offer. A larger item promoted there is named by the round and stays promoted with no task. The other three copies agree on the test.
- **Counter**: Wrong if the promote offer were held to small, clear items elsewhere in backlog.md; the paragraph limits only the batch.
- **Impact on plan / report**: state the test in cleanup.md alone and have the other three name it.

Coverage: read the whole diff of the listed files, `rest-of-flow.md`, `growth.md`, `cleanup.md`, `checkpoint.md`, `in-a-flow.md` and `area-cleanup.md` nearly whole, and the parts of the other pages, of `probes.rs`, `run_list.rs`, `checkpoint.rs` and `milestones.rs` that bear on a candidate. Ran `tomlctl owners list` with one `--touching` per file under claude/ plus CLAUDE.md and `growth.md`, and `rg` sweeps for the premise, drop, limit, cleanup tag, forced lens and `recheck_milestone` wording; ran no tests. Ruled out: the shared store-writer block in seven agent files (a checked shared block); the modes and the one-probe rule in `plan-review.js` and `plan-review-lead.md` (one enforces what the other asks); what `gone` means in `review-pipeline.js`, `review-verifier.md` and `verifying.md` (they agree, and the change removed the one difference); `/apply`'s arguments in `apply.md`, `apply-engine` and CLAUDE.md (a carrier and its engine, agreeing); a new page or table shown beside its neighbour in `rest-of-flow.md:39` and `write-and-prove.md:19` (two different accounts); a changed criterion in `rest-of-flow.md:85` and `elaborate.md:30` (same rule, each at its own point of the commit order); "change only what the item names" in `cleanup.md` and `replan.md` (constraints of two kinds of row); the harness tests' setups.
