Verdict: About 45% of open items map cleanly on both axes; `debt`, `bug` and `flaky-test` mostly give what-it-is, while `question` and `annoyance` (`tomlctl/src/backlog/schema.rs:94`) do not; detail can be recovered only as verbatim spans with gaps left empty, so migration needs an agent reading each open item.

```toml sources
read_at = "b9b4ef9fde8f5deb500336fa1b63a0d0d4df05ee"
dirty = ["docs/flows/flow-steering/brief.md"]

[[source]]
path = "docs/flows/flow-steering/brief.md"
claim = "The proposed axes (defect, debt, direction, question; ready, needs a decision, needs investigation) and the proposed detail fields"

[[source]]
path = "tomlctl/src/backlog/schema.rs"
line = 94
claim = "The seven present kinds"

[[source]]
path = "tomlctl/src/review/query.rs"
line = 604
claim = "Parked review findings are written into context under the fixed labels Challenges, Alternative and Adoption cost"

[[source]]
path = "claude/skills/backlog-capture/SKILL.md"
line = 186
claim = "The context field's stated purpose is the workaround or the next reader's first step"

[[source]]
path = "claude/skills/backlog-clear/SKILL.md"
line = 85
claim = "Unattended clearing picks untiered rows by kind debt or annoyance"

[[source]]
path = ".claude/backlog.toml"
claim = "This repository's items, one of the seven stores counted and sampled"
```

## Answer

- **Clean on both axes:** 40 of 97 sampled open items; weighted to all 281 open items, about 126 (45%). What-it-is alone is clean for about 56%, what-it-needs-next for about 72%.
- **Maps by kind:** `bug` to defect (10 of 12), `flaky-test` to defect (7 of 8), `debt` to debt (15 of 24), `direction` to direction (13 of 20).
- **Needs judgement:** `question` (8 of 20 are real questions; the rest are mostly defects waiting on a decision), and every `annoyance` and `other`, whose kinds say nothing about what the item is.
- **Next step comes from the text, not the kind.** Kind alone matched my reading on 48 of 66 clear items; kind plus wording such as "decide" or "confirm" matched 58, tuned on the same sample.
- **The proposed values do not cover everything:** 13 of 97 wait on a trigger, another item, an outside party or a person, or need nothing done; 6 of 97 are none of the four what-it-is values.
- **Detail is recoverable by moving the author's own sentences, never by rewriting.** Problem is always present; a proposal in 77 of 97, the value in 75, what would settle it in 39. Empty must be a legal value.
- **Only 15 of 281 open items split mechanically,** by labels the review hand-off writes. The rest need an agent.
- **Migration rule that follows:** keep the old kind and whole `context` verbatim, propose both axes, mark the unsure ones unclassified, and report them.

## Method and limits

Seven of the eight listed repositories hold a backlog store: 2,767 items, 281 of them open. I read 97 open items, drawn at random per kind and spread over the seven stores, plus 48 closed items, whose texts were cut short in places. One reader labelled them once, so the percentages are estimates, not measurements; the small strata (`bug`, `annoyance`, `flaky-test`, `other`) are weak on their own. "Clean" for what-it-is means the kind's obvious target is right; for next step it means the text itself says so.

| Kind | Open items | Sampled | What clean | Next clean | Both clean |
|---|---|---|---|---|---|
| debt | 109 | 24 | 15 | 19 | 14 |
| question | 61 | 20 | 8 | 17 | 8 |
| direction | 59 | 20 | 13 | 11 | 7 |
| bug | 19 | 12 | 10 | 8 | 7 |
| annoyance | 18 | 10 | 0 | 6 | 0 |
| flaky-test | 12 | 8 | 7 | 4 | 4 |
| other | 3 | 3 | 0 | 1 | 0 |

## Findings

- **Library/API or file**: `tomlctl/src/backlog/schema.rs:94` `KINDS`
- **Source**: labelled sample of 97 open items over seven stores
- **Evidence-grade**: medium
- **Finding**: `question` records the next step more than the thing, so do not migrate it to question by rule.
- **Details**: Of 20 sampled open questions, 8 are real unknowns, 8 are defects, 2 are debt and 2 are directions. For next step, 8 state a decision, 8 an investigation and 1 a ready fix; 3 are unclear. Of 12 closed questions read, about 8 ended in a change to code or docs rather than only an answer.
- **Counter**: A second reader who holds that "decide whether this is right" makes the item a question, not a defect, would move most of the 8.
- **Impact on plan / report**: Migration reads each open question. The definition of question should say that an item with a known fault is a defect needing a decision.

- **Library/API or file**: `tomlctl/src/backlog/schema.rs:94` `KIND_ANNOYANCE`, `KIND_FLAKY_TEST`, `KIND_OTHER`
- **Source**: same sample; `claude/skills/backlog-clear/SKILL.md:85`
- **Evidence-grade**: medium
- **Finding**: Three kinds have no counterpart on the new axes, and two of them carry information the axes would lose.
- **Details**: The 10 annoyances read as 5 defects, 4 debt and 1 environment fact. Flaky tests read as defects, but their intermittence sets how they are handled, so keep it as a tag. `backlog-clear` chooses untiered rows by `debt` or `annoyance`, so its eligibility rule has to be restated on the new axes.
- **Counter**: Wrong if the plan keeps the old kind as a stored field, in which case nothing is lost.
- **Impact on plan / report**: Carry `flaky-test` into a tag at migration, and change the `backlog-clear` rule together with the field.

- **Library/API or file**: `docs/flows/flow-steering/brief.md`, success criterion on what an item needs next
- **Source**: same sample
- **Evidence-grade**: medium
- **Finding**: Ready, needs a decision and needs investigation leave out items that can only wait or that a person outside the repo must act on.
- **Details**: 13 of 97 fit none of the three: flaky tests kept in case they recur, tool faults waiting on an upstream release, proposals tied to a future trigger or to another item, and go-live steps only a person can do. Separately, 6 of 97 are none of defect, debt, direction or question: pending setup steps and facts about the environment or a measurement.
- **Counter**: Wrong if such items are meant to leave the backlog, for example dismissed with a reason or kept as docs, instead of being classified.
- **Impact on plan / report**: Decide between a fourth next value, such as waiting with its trigger in words, and a rule that these items are closed or moved.

- **Library/API or file**: `docs/flows/flow-steering/brief.md`, success criterion on directions
- **Source**: pattern count over all 281 open items, and the 20 sampled directions
- **Evidence-grade**: medium
- **Finding**: A direction cannot default to needs a decision, because many already record the user's request or decision.
- **Details**: Wording that attributes the idea or a choice to the user or owner appears in 20 of 59 open directions, and I read it in 10 of the 20 sampled. Some settle the whole direction; others settle that it is wanted and leave design choices open. Asking again would put an answered question to the user.
- **Counter**: The wording may overstate what the user approved, since an agent wrote it.
- **Impact on plan / report**: Migration should carry recorded user decisions across and pose only what is still open.

- **Library/API or file**: `tomlctl/src/review/query.rs:604`
- **Source**: label count over all 2,767 items
- **Evidence-grade**: high
- **Finding**: Mechanical splitting of `context` is possible only for items parked from a review.
- **Details**: The review hand-off writes `Challenges:`, `Alternative:` and `Adoption cost:` on their own lines. 21 items carry the alternative or cost label, 15 of them open. Only 27 of 281 open contexts contain a line break at all; informal labels such as a fix or workaround prefix occur but vary too much to parse.
- **Counter**: A wider label pattern than the one I used could find more items, though not more than the labels the authors wrote.
- **Impact on plan / report**: Split the review labels in code; everything else is agent work. The review hand-off should write the new fields directly.

- **Library/API or file**: `docs/flows/flow-steering/brief.md`, structured detail (problem, proposal, value, what would settle it)
- **Source**: 97 sampled items checked field by field; `claude/skills/backlog-capture/SKILL.md:186`
- **Evidence-grade**: medium
- **Finding**: The four proposed fields can be filled from existing words where the words exist, but they have no place for the workaround or for where the item was seen.
- **Details**: Present in the text: problem 97, proposal 77, value 75, what would settle it 39. About 25 items give a workaround, which the capture skill names as the context's main purpose, and many give a date, run or measurement. The last field is mostly filled for questions (16 of 20) and rarely for defects or debt (8 of 36). A few long items are dated logs whose later lines correct earlier ones, so moving single sentences could revive a superseded claim.
- **Counter**: Wrong if sentences often mix two fields so closely that a verbatim split reads badly; I judged presence and did not perform the splits.
- **Impact on plan / report**: Add a workaround field and somewhere for the remaining text. A check can hold the no-invention rule: every migrated field must be a substring of the old `context` or `summary`. Closed items need no split; keep their text whole.

Coverage: read in full the brief, the `backlog-capture` skill and the 97 sampled open items except the ends of the very longest; parts of `schema.rs`, `query.rs` and `backlog-clear`. Read shortened texts of 48 closed items. Counted kinds, statuses, labels and user-attribution wording over every stored item. Ruled out: classifying by kind alone (48 of 66), and treating the 58 of 66 from wording rules as a migration accuracy, since the rules were written after reading the sample. Not done: a second labeller, a trial split, or reading the other 184 open items.
