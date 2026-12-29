# What the flow costs now

Before is commit 396e04bf, as in [what-to-remove.md](what-to-remove.md); after is commit 51acfe71. Sizes are bytes, from `git ls-tree -r -l <commit>`. Views are tasks 22 to 29, 94 and 95 of milestone D (4 lite, 6 deep), 90th percentile by nearest rank; the older views were of other tasks. Agents and stops are counted from the pages, not from a run.

| Figure | Before | After | What moved it |
|---|---|---|---|
| plan-engine references | 199,046 | 214,778 | elaborate.md, rest-of-flow.md, two planning pages; approve.md fell |
| implement-engine references | 417,332 | 421,115 | small debts, picks, pages of earlier milestones; checkpoint.md fell |
| plan-engine SKILL.md | 16,776 | 17,256 | pointer to rest-of-flow.md |
| implement-engine SKILL.md | 33,679 | 33,731 | step conditions |
| plan-worker-deep.md | 42,211 | 43,253 | neighbours' work, last look (lite rose as much) |
| elaborate.md | 39,659 | 45,493 | account, run-record and backlog reads, small review |
| rest-of-flow.md | none | 6,857 | new: the account |
| checkpoint.md | 14,269 | 12,096 | per-milestone questions moved out |
| approve.md | 22,591 | 21,878 | keep questions out |
| open-and-challenge.md | 33,781 | 35,623 | request copy, point-by-point read-back |
| write-and-prove.md | 37,963 | 39,875 | listing in directions, one owner per capability |
| plan-flow-after.md (review-engine) | 10,599 | 14,438 | small review |
| Lite view, median / p90 | 10-13k / 14-20k | 19,873 / 22,556 | built, owner and decision sections |
| Deep view, median / p90 | 16-18k / 27-34k | 20,771 / 31,691 | same; long task texts |
| Keep questions | one per later milestone | none | taken out |
| Second read-back | always | only on a changed point | narrowed |
| Premise rerun | every launch | when `plan next` asks | narrowed; no agents |
| Reproduce check | all fixes, checkers and verifiers | defects, verifiers | cleanups and checkers out |
| Small review | none | risky later milestone | brought in |
| Account of work left | none | one open question when due | brought in |
| Planning: agents | investigators, challenger, cold readers, review | same | unchanged |
| Planning: stops | second read-back; one question per later milestone | second read-back only on change; no keep questions | fewer |
| Elaboration: agents | one cold reader | plus, if risky: surveyor, lead three times, finder cells, verifiers or checkers | small review |
| Elaboration: stops | decisions | plus account when due, and the review's user findings | brought in |
| Milestone: agents | workers, reproduce, duplicate check | up to 3 more workers; fewer reproduce agents | small debts; narrowed check |
| Milestone: stops | none | none | unchanged |
| Checkpoint: agents | review, fix and cleanup workers | same ceiling | architecture lens takes a cell; cleanup takes picks |
| Checkpoint: stops | offer, triage, backlog, one per remaining milestone | offer, triage, backlog, account if due | fewer |

UI directions and finished looks did not change the count.

## Reading it

So far no milestone has run on the new pages, so these figures are of text and design, not of cost in use.

What rose, and what could be taken out for it:

- **plan-engine references, elaborate.md, plan-flow-after.md, elaboration agents and stops**: the small review. Take out section 14 and its trigger; the cold read stays.
- **rest-of-flow.md, and the account's stop**: the account. It could keep only the listing and the question.
- **elaborate.md, the run-record reads**: the reads of earlier runs could be cut to departures and denied requests.
- **open-and-challenge.md, write-and-prove.md**: the request copy, aside and listing rules. Take out whichever never changes a plan.
- **implement-engine references, milestone agents**: small debts in replan.md and picks in cleanup.md; either could go back to the backlog.
- **Both SKILL.md bodies**: pointers and conditions that go with the parts above.
- **Worker bodies**: the neighbours' work and last-look paragraphs; drop them if copies do not fall.
- **Worker views**: cap the built-tasks and owner lists harder, or quote less of the decisions.

## After three feature milestones

Take these from real runs and set them beside this note (B-c3b389d3):

1. A milestone's own copies (`tomlctl plan duplicates`); the aim is at most two in shipped code.
2. A milestone's agents and stops, planning and checkpoint included.
3. The text its sessions read.
