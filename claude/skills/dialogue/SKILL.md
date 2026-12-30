---
name: dialogue
description: "The one rule every flow orchestrator follows when it asks the user something or reports to them — picker or plain chat, the leave-it option, reasons taken from the picked label, problem first, batching, never answering for the user, the worker relay, the platform limits, when to ask now and when to hold, and how to write a debrief. Loaded by the flow carriers' pre-flight; not for direct use."
---

# Dialogue

This is the one rule for every question you put to the user, every page you show them and every report you give them, in every flow engine. The engines keep only each question's content and each report's data; where an engine's text disagrees with this rule on how to ask, when to ask or how to report, this rule wins.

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
9. **Answers add.** An answer adds to what the user asked for and never replaces it. Nothing they asked for is dropped unless they say so. What they say in passing is a note until they say it belongs.

## When to ask

A question that stops a run has to be worth the stop. Ask at once when any of these holds:

- the answer changes what runs next, and nothing else can run without it;
- what is about to happen is hard to unwind, or is a compromise the user has not made;
- a worker is waiting on the answer and holds its files;
- the user is already here: they have just typed the command, or the run has just stopped for another reason.

Otherwise hold it: carry on with the work that does not depend on the answer, and put the question in the debrief, with your recommendation and what waits on it. Hold a question only when the store already carries it, such as a parked row or a posted question, or once you have written it there, so a session that ends loses nothing. Holding a question is never answering it: nothing that depends on it goes ahead on an assumed answer.

## Pages

A page the user is to look at is served on the local network, and they get its URL. Never open a browser for them, and never hand over a file path in place of the URL: they may be at another machine.

```bash
python3 -u -m http.server 0 --bind <address> --directory <folder>
```

1. Run it in the background. `<address>` is this machine's own address on the local network, on Linux the `src` that `ip -4 route get 1.1.1.1` prints, and never `0.0.0.0`. Port `0` takes a free port, and the first line of output names it.
2. `<folder>` holds the page and the files it loads, and nothing else, since anyone on the network can read what is in it. Copy the page into a folder of its own when it sits among other files.
3. Fetch `http://<address>:<port>/<page>` once to see that it answers, then give that URL ahead of any question about the page.
4. Stop the server once the user has answered or says they are done.

The local network is as far as a page goes: no tunnel, no hosting service. When it cannot be served, say why and give the file's full path.

## Reports

A report is a debrief: what you would tell the person who owns this work if they sat down beside you now. Compose it for this run. There is no template, no fixed set of headings and no required order beyond the first lines.

**Open with the outcome**: what happened and where that leaves the goal, in a sentence or two, and whether anything is needed from the user.

**Then write what is worth their attention.** Consider these, and use the ones this run gives you something real to say about:

- what the work now lets them do, and anything about how it went that changes how far to trust it;
- what comes next, and why that and not something else;
- actions only they can take, each concrete enough to do from the page;
- decisions still open, each with your recommendation;
- choices made without them that they might have made differently, with how to reverse each;
- what the run taught you: an assumption that proved wrong, a later milestone that no longer looks worth doing, a better direction that came into view;
- an offer to do something useful, such as exploring a direction, a review of the work so far, or clearing related backlog.

The list is a prompt, not a checklist, and something it does not name can matter more. An offer comes from something seen in this run and says what it would gain; never close with a standing menu.

**Leave the rest out.** A line earns its place when the user would act, decide or think differently for reading it. Counts, allowed commands, ids of routine records and steps that went as planned fail that test; the stores keep them, and one pointer to the full record is enough when someone may want it. Never file a detail under a heading because it is the nearest fit: when it has no natural place, it probably does not belong. Merge items that share a cause.

**Some things are never left out**, however short the report:

- a failure, a check that did not run, or work that is not finished;
- an action, command or edit outside what the run was allowed to do;
- a compromise, or a choice that is hard to reverse, made without the user;
- a question still waiting for an answer, and what it holds up;
- a person's step that is due now or blocks what comes next.

**Say a thing once.** Do not repeat what an earlier report of the flow told the user unless it changed, or it is now due or blocking. A step that is not due yet is left out until it is; the report that closes the flow lists every step still outstanding.

**Form follows content.** Use prose for what happened and why, a numbered list for actions, a table for a real comparison, and a heading only when the report is long enough to need finding your way in. Match the length to what there is to say: a clean run may need three sentences.

Put ids only as trailing references in parentheses. Name no store field, verb or tier in prose. Print a warning block once per invocation, never again at a later step.

Each engine says which facts its reports draw on and which of them the user must see. It supplies material, not a shape.
