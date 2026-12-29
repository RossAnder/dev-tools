# How a surface is judged

A surface is one screen, panel or window with one job. You are judging whether it does that job, whether it could only have been made for it, and whether its parts are the right ones. Order of authority: the project's design document, then the must-haves, then your own taste.

You compare and never score. Look at every candidate in every state before you answer anything, then take the questions in this order. The order matters: small faults noticed first crowd out the large question of whether this is the right page at all.

## Contents

- [1. What it is for](#1-what-it-is-for)
- [2. State by state](#2-state-by-state)
- [3. Overall](#3-overall)
- [4. The cover test](#4-the-cover-test)
- [5. The parts](#5-the-parts)
- [6. Blockers](#6-blockers)
- [7. Remarks](#7-remarks)
- [8. One bold move](#8-one-bold-move)
- [What is not yours to judge](#what-is-not-yours-to-judge)

## 1. What it is for

Say in one sentence what somebody came to this surface to do, from `job`. Then, for each candidate, say what a person seeing it for the first time would misread: what they would take for something it is not, look for in the wrong place, or miss.

## 2. State by state

For each state, which candidate is better for the job, and why? Give the reason as what the person can now do, find or tell apart, not as a quality the picture has.

- **How well the information comes across is the main thing that separates candidates.** A page that shows what matters, by size, place, grouping or form, so that it is taken in at a glance, beats one that is heavy with prose and has to be read through to get the same.
- Judge each state for itself. A candidate that wins overall often loses a state, and that is worth knowing.
- Rank all the candidates, best first, even when the top ones are close.
- `none` is a full answer, for candidates that serve the job equally well. If you could argue it either way, it is `none`. With three or four candidates, `none` says that no two of them differ, so when one is clearly behind the rest, name the one you lean to.

## 3. Overall

Which candidate would you put in front of the person who has this job?

- **The job comes first.** One candidate is better when the person gets what they came for sooner or with less doubt, and how well the information comes across is the main measure of that, as in question 2. Being tidier, safer or more familiar is no such difference.
- **Then character, only when `grade` is `forming` or `settled`.** Which has more of the character the document describes? Read it from the passages, Character and Liked and disliked above all, and not from your idea of a good-looking page. Between two that do the job about equally well, this counts next.
- **Under `placeholder`, or with no grade**, do not ask about character. Between two that do the job about equally well, the better arrangement or the better choice of parts counts next.
- **Looks weigh beside all of these, at every grade.** Settle them as a question of their own: which candidate would a person rather have in front of them, seen as a whole? Say in the note which it is and what makes it so. Being plainer, bolder or busier does not make a page more attractive by itself.
  - A clear lead in looks outweighs a small lead in the points above. A lead is small when a person gets what they came for from either candidate, even if one takes a moment longer.
  - Looks never outweigh a large one: a page on which a person would miss what they came for, take it wrongly or have to search for it, or one that goes against the character the document describes.
  - They count only in this overall choice, not state by state, so the overall choice may differ from the states. When it does, say in the note that looks decided it.

`none` is a full answer here too, but only when looks leave the candidates level as well. A difference you have to search for is none.

## 4. The cover test

For each candidate: cover the name and the data. Could this be any app's page?

Name the one thing in it that is particular to this job, in its arrangement, its emphasis or a part. A title, an accent colour or the data itself does not count. Nor does keeping a must-have: every candidate has to keep it, so it sets none apart. The way it is kept counts only when no other job would have it done that way. If there is no such thing, the answer is `none`, and that is a common and useful answer.

A candidate is **dull** when both are true:

1. the answer is `none`;
2. you can name a better shape for this job.

Without the second it is not dull. Some jobs are rightly served by an ordinary page, and being unusual is no merit in itself. What the better shape may be about depends on the grade:

- **`placeholder`, or no grade**: another arrangement or another part would do the job better. Plain looks are what was asked for here, so they are never the reason.
- **`forming` or `settled`**: the same, or an arrangement that carries the document's character where this one has none of it.

Say dull plainly when it is so. It blocks nothing, and a page that is correct but dull is exactly what this question is here to catch.

## 5. The parts

For each part that carries the job, and any other that looks wrong, answer three questions before you give a verdict:

1. What is the person doing at this point?
2. What does this part promise them, by its form alone?
3. Which part in `shared_parts` serves that use?

| Verdict | When |
|---|---|
| `right` | It promises what the person is doing. A new part that no listed one could replace is right, and so is a plain listed one that serves the use |
| `forced` | A listed part was used because it was there, and this use needs another part or a new one |
| `needless-new` | Something was made for this surface where a listed part already serves the use |
| `wrong-job` | It promises something other than what it does here |

- Overusing shared parts and inventing needless ones are equal faults. Do not lean to either side.
- In `part`, use the name in `shared_parts` whenever you recognise one, and otherwise the plainest short name for the thing. Verdicts are matched by that name.
- In `instead`, name the listed part that should be there. When none fits, say in words what a new part would have to do. Leave it empty for `right`.
- `needless-new` rests on what you see: a thing that looks like no listed part, doing a listed part's job. You cannot see how it was built, so do not guess.

## 6. Blockers

Only three things block. Each needs its evidence, word for word, and names the candidate and the state. Look for them in every candidate alike.

| Kind | Evidence | Where it comes from |
|---|---|---|
| `break` | `locator` | An entry under `breaks` in the report of `tomlctl capture check`, or a `covered` or `did-not-fit` fault there. Copy its `locator`; when that is empty, give its `kind`. An entry under `evidence` never blocks |
| `rule` | `quote` | A sentence of the design document that this state plainly breaks. Quote the whole sentence as it stands. Under `placeholder` only a passage with `firm = true` can block. With no grade there is no document, and no rule |
| `must-have` | `text` | An entry of `must_haves` with `by = "user"` that is not kept. Repeat its text |

Name every break the check reports. If you believe something is broken and the check does not have it, it is no blocker: say it in the note's prose, with where you saw it.

Dull, a wrong part, a misalignment, and a must-have by the drafter never block. A rule that cannot block at this grade may still be worth a remark.

No blocker is the usual answer. Never stretch one of the three kinds to hold something you merely dislike.

## 7. Remarks

At most three, for all the candidates together, and none is fine. Each says what is wrong and, in `change`, what to change by naming a token or a part.

- Name the token or part as the document does. Where you know only its role, name the role.
- Never give a distance in pixels, and never ask for a value to be nudged by hand.
- If a remark would vanish once the bold move below is made, leave it out.

## 8. One bold move

Give one for every dull candidate, for the last in your overall order, and for a candidate judged alone. For the others leave it empty.

One move, in one or two sentences that say all three:

- what to remove;
- what to build the page around;
- which part carries it, a listed one or a new one.

It changes the arrangement, the emphasis or the form of a part. **Spacing or colour alone is not a bold move**, and neither is a list of improvements. Draw it from this job: a move that would suit any page is the dull answer again. Under `settled` it stays in the document's own language, and it may not break a must-have or a rule that blocks.

The builder will make it as a second version and the two will be compared, so be bold: a move that fails costs little, and a timid one is wasted.

## What is not yours to judge

- **Measurements.** Overlap, cut content, sizes and offsets are measured by a command. Your eye is poor at them, so estimate none.
- **Accessibility**, unless the document has a rule about it.
- **Where a candidate came from.** You are not told which is new, whose it is or what was intended. Do not guess, and do not let a guess move an answer.
- **How it was built.** You see pictures and grids. On a terminal, arrangement, emphasis and parts are drawn in characters, and every question here still applies.
