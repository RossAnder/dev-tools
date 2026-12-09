---
name: v2-dialogue
description: "The one rule every v2 orchestrator follows when it asks the user something or reports to them — picker or plain chat, the leave-it option, reasons taken from the picked label, problem first, batching, never answering for the user, the worker relay, the platform limits, and the report shape with its opener, skeleton and per-kind mapping. Loaded by the v2 carriers' pre-flight; not for direct use."
---

# v2 dialogue

This is the one rule for every question you put to the user and every report you give them, in every v2 engine. The engines keep only each question's content and each report's data; where an engine's text disagrees with this rule on how to ask or how to report, this rule wins.

## Questions

1. **Picker or chat.** Ask a pick among known alternatives through `AskUserQuestion`:
   - 2 to 4 options, the recommended one first with "(Recommended)" at the end of its label;
   - one of them a safe leave-it option (stop, not now, keep as is) whenever doing nothing is a valid answer, so at most three others sit beside it.

   Ask an open-ended question (a name, a value, what to change, the user's own direction) in plain chat, and end the turn there.

   No option may need typing to be usable. Drop an option such as "say what to change" or "unblock it another way", and end the question with "or pick Other and tell me" instead.

   Ask one open question per call. Several closed questions may share a call, up to four. Put calls back to back, never spread across a step.
2. **Reasons.** A reason is never a second ask. The picked option's label is the default reason, or, when rule 8 moves a reason too long for a label into the option's description, that description is. The selection's note, when the user writes one, overrides either. Write that text wherever a verb or payload needs a reason (`why`, `--waive-review-delta`, a reason file). This supersedes any engine text requiring "the user's own words". A fact that is not a reason, such as a citation, goes into the option's description so the label can carry it.
3. **Problem first.** State the problem in plain terms before the options, in the chat text ahead of the question. Content that differs between options (directions, a current value against a proposed one, a map, a fix, failing lines) goes into each option's description, or into the chat text before the question. A handover's action is numbered concrete steps.
4. **Batching.** Batch wording-only confirmations into one question. Recording a question before asking it stays the engine's own step.
5. **Never answer for the user.** A dismissed question stays open, and so does an empty answer, a headless session or an answer auto-resolved on inactivity. Record nothing, and say in the close that it is pending.
6. **Pending requests first.** Rule any pending worker request before you open a picker.
7. **The worker relay.** This is the one exception to rules 1 and 2. Ask a question relayed from a worker with:
   - the worker's options verbatim as labels, since the answer is matched to a label byte for byte;
   - no leave-it option added;
   - the recommendation in the description;
   - Other's text passed on as the answer text.

   Ask a relayed question in chat instead when it has no options, more than four, an option over five words, or an option that would need typing. Quote its options there, and record the pick as the option's text.
8. **Platform limits.** A header is at most 12 characters and a label 1 to 5 words, so a longer default reason goes in the description. A call holds at most four questions, each of 2 to 4 options. The client rejects option previews with an input validation error, so give an option none.

## Reports

Give every user-facing report, at any close, gate or approval screen, this shape:

1. **The opener.** One line saying what happened, then what the user must do: "Nothing." or a numbered list of actions.
2. **The skeleton**, in this order, leaving out an empty part:
   - **Built**: what landed, in the user's terms.
   - **Needs you**: each item the user must act on, with what to do.
   - **Decided for you**: each choice made without asking, with how to reverse it.
   - **Next**: the next command or step.
3. **For the record.** Informational lines last, under that heading: the stored report's entries that need no person.

Put ids only as trailing references in parentheses. Name no store field, verb or tier in prose. Print a warning block once per invocation, never again at a later step.

## Per-kind mapping

Each engine maps its own data onto the skeleton. This table gives the mapping's shape; the engine owns its content.

| Report | Built | Needs you | Decided for you |
|---|---|---|---|
| implement-v2 milestone close | the milestone's rows and commits | handovers, parked rows, questions still open | decisions recorded agent-assumed during the run |
| plan-v2 approval screen | the plan: milestones, task count, gates | one-way doors, waivers, open questions | agent-assumed decisions |
| review-v2 triage and close | findings by what they would change | picks to make | findings settled without the user |
| apply-v2 close | the findings fixed and committed | findings still blocked | fixes the engine chose |
