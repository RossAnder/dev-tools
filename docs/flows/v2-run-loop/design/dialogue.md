# The v2-dialogue skill

`claude/skills/v2-dialogue/SKILL.md` is the orchestrator's one rule for asking the user and reporting to the user, in every v2 engine. Its frontmatter `name` is `v2-dialogue`; its description says it is loaded by the v2 carriers' pre-flight and is not for direct use. It states the rule once; the engines keep only each question's content and each report's data.

## Questions

1. **Picker or chat.** A pick among known alternatives goes through `AskUserQuestion`: 2 to 4 options, the recommended one first with "(Recommended)" at the end of its label, plus a safe leave-it option (stop, not now, keep as is) whenever doing nothing is a valid answer. An open-ended question (a name, a value, what to change, the user's own direction) goes to plain chat and ends the turn. No option may need typing to be usable: an option such as "say what to change" or "unblock it another way" is dropped, and the question says "or pick Other and tell me" instead. One open question per call; several closed questions may share a call, up to four. Calls go back to back, never spread across a step.
2. **Reasons.** A reason is never a second ask. The picked option's label is the default reason, or, when rule 8 moves a reason too long for a label into the option's description, that description is; the selection's note, when the user writes one, overrides either. Write that text wherever a verb or payload needs a reason (`why`, `--waive-review-delta`, a reason file). This supersedes any engine text requiring "the user's own words". A fact that is not a reason, such as a citation, goes into the option's description so the label can carry it.
3. **Preview.** Give options a `preview` whenever they differ in content: directions, a current value against a proposed one, a map, a fix, failing lines.
4. **Batching.** Wording-only confirmations are batched into one question. Recording a question before asking it stays the engine's own step.
5. **Never answer for the user.** A dismissed question stays open, and so does an empty answer, a headless session or an answer auto-resolved on inactivity: record nothing, and say in the close that it is pending.
6. **Pending requests first.** Rule any pending worker request before opening a picker.
7. **The worker relay.** A question relayed from a worker is asked with the worker's options verbatim as labels (the answer verb matches a label byte for byte), no leave-it option added, the recommendation in the description, and Other's text passed as the answer text. A relayed question with no options, more than four, or an option over five words or one that would need typing, is asked in chat, quoting the options, and the pick is recorded as the option's text.
8. **Platform limits.** A header is at most 12 characters, a label 1 to 5 words, so a longer default reason goes in the description, and a call holds at most four questions of 2 to 4 options.

## Reports

Every user-facing report, at any close, gate or approval screen, has this shape:

1. **The opener**: one line saying what happened, then what the user must do: "Nothing." or a numbered list of actions.
2. **The skeleton**, in this order, omitting an empty part:
   - **Built**: what landed, in the user's terms.
   - **Needs you**: each item the user must act on, with what to do.
   - **Decided for you**: each choice made without asking, with how to reverse it.
   - **Next**: the next command or step.
3. **For the record**: informational lines last, under that heading (the stored report's `needs_person = false` entries).

Ids appear only as trailing references in parentheses. No store field, verb or tier name appears in prose. A warning block is printed once per invocation, never repeated at a later step.

## Per-kind mapping

Each engine maps its own data onto the skeleton; the skill gives the mapping's shape, the engine owns its content:

| Report | Built | Needs you | Decided for you |
|---|---|---|---|
| implement-v2 milestone close | the milestone's rows and commits | handovers, parked rows, questions still open | decisions recorded agent-assumed during the run |
| plan-v2 approval screen | the plan: milestones, task count, gates | one-way doors, waivers, open questions | agent-assumed decisions |
| review-v2 triage and close | findings by what they would change | picks to make | findings settled without the user |
| apply-v2 close | the findings fixed and committed | findings still blocked | fixes the engine chose |
