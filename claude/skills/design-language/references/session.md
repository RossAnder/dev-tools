# How a design session runs

Seven steps, from the code to a document with a grade. The session is as long as the user wants it. Tell them at the start that they can stop at any point: what is settled by then is written down, and the rest becomes the document's open questions.

## Contents

- [The draft](#the-draft)
- [1. Read the code](#1-read-the-code)
- [2. Take the references](#2-take-the-references)
- [3. Study each one](#3-study-each-one)
- [4. Play back the character](#4-play-back-the-character)
- [5. Show the choices](#5-show-the-choices)
- [6. Ask how settled it is](#6-ask-how-settled-it-is)
- [7. Write it down](#7-write-it-down)
- [A revision](#a-revision)
- [The short session a plan starts](#the-short-session-a-plan-starts)
- [One area](#one-area)
- [Adding one accepted pattern](#adding-one-accepted-pattern)

## The draft

Everything the session learns goes into a draft beside the design document, named `<stem>.draft.md`: `docs/DESIGN.draft.md` for `docs/DESIGN.md`, and also when the project has no document yet.

```markdown
# Design draft: not settled

Working notes of a design session begun on 2026-03-04. Nothing here is decided until it stands in the design document. Do not build from it or judge by it.

- Mode: first session, whole project
- Document: docs/DESIGN.md
- Next: step 2, references

## 1. What the code shows
```

- Save each step before starting the next, and within a step save each answer as it comes, in the user's words. Bring the `Next` line up to date each time.
- Write down what a new session could not find again: what an image showed, what each pair of specimens differed in, and which was chosen. The images and pages themselves may be gone by then.
- `.claude/design.toml` never names the draft, in any key, and it is never staged. Whoever commits stages the other files by path.

**Look for a draft first**, before step 1, in every mode but the last. The declared document says where it would be. With nothing declared, look for one:

```bash
git ls-files --cached --others -- '*.draft.md'
```

Only a file that opens with the heading above is one. When there is a draft, say in two sentences what it settled and where it stopped, then ask through the picker: go on from it (recommended), start afresh, which deletes it, or leave it and stop. Going on, first read what changed in the code and the document since it was last saved, and correct what no longer holds.

## 1. Read the code

Find out, before asking anything:

- **The document**, declared or not. Look for a design or style document in the usual places and in what `CLAUDE.md`, `AGENTS.md` and the README point to. Where one exists, it answers most of what follows: read it whole, and treat what it says as settled unless the code disagrees or the user reopens it. When several could be the one, ask which.
- **Tokens**: where colours, sizes, spacing, radii and motion are defined, and which names are used.
- **Fonts**: which are named, where they come from, and which one is actually drawn.
- **Shared parts**: each one, the job it does, and how many screens use it. Count the uses with a search and leave tests out. Note the parts nobody uses.
- **Screens**: what there is, and what each is for.
- **What is inconsistent**: two parts doing one job, one part doing two, near-identical colours or sizes, screens with looks of their own. `tomlctl design looks` lists literal looks once a design is declared; before that, search for them.

Then look, since code does not show how a screen feels. Where the project has a capture command, use it as the `ui-capture` skill says, into the session's scratchpad directory. Otherwise ask the user for a screenshot of the one or two screens that matter most.

Tell the user in a few sentences what you found, so that they can correct a misreading. Put what the code cannot answer into the questions of the later steps, and never ask what it can.

## 2. Take the references

Ask, in plain chat, for something whose look or feel they like: an image, a link or another app. None is a fine answer. Then take them **one at a time**, and for each ask what to take from it and what to leave. "I like this" is where the question starts: is it the calm, the numbers, the way it uses colour?

| It is | Do |
|---|---|
| an image | read it |
| a link | fetch it. A fetch often gives the words and not the look, so say what you could see and ask for a screenshot of the part they mean |
| a page that cannot be read, or an app | ask them to describe it, or for a screenshot |

Never describe the look of something you have not seen as though you had.

The project's own screens are references too. Ask once which of them feels right and which feels dull, and keep the exact words: they are what the document's "Liked and disliked" is made of.

Save for each what [document.md](document.md#references) lists.

## 3. Study each one

Say what makes it work, in five terms: **type, density, colour, shape and motion**. Be specific enough that someone could be wrong about it. "It feels clean" says nothing; "there is one large size and everything else is small, so the eye has one place to land" can be used.

A still image shows no motion. Leave that term out unless it was seen or described.

Then connect it to this project: what the reference does for its own readers, whether this project's readers need the same, and which tokens or parts would carry it. Say so when a thing the user likes would work against what their screens are for. Where two references pull apart, name it, since that is a real choice and belongs in step 5.

Steps 2 and 3 run together: study one reference with the user before asking for the next.

## 4. Play back the character

Write what you have understood in a few sentences: how the design feels, what it puts first, and what it never does. [document.md](document.md#character) says how to tell sentences that say something from sentences that say nothing.

Give it to the user in plain chat and ask what is wrong with it. That is easier to answer than whether they like it. Rewrite it with their words where they gave some, and play it back again if much changed. Go on when they recognise it.

## 5. Show the choices

Show what is still open as specimens in pairs. [specimens.md](specimens.md) says what makes a pair fair, how to fill [the page](../assets/specimens.html), how to do it for QML and a terminal, and how to read the line the user pastes back. Use the project's real parts and real data.

Go through these in order, since each builds on the one before, and skip whatever the code, the document or a reference has settled:

1. type
2. colour
3. density
4. the main controls, and which of two parts does a job that both do now
5. one screen, with everything chosen so far put together

One page at a time, with two or three pairs on it. Save each answer line before drawing the next page, together with what each pair differed in. When the user is choosing quickly and the same way each time, you know enough: go to the whole screen.

The last one is drawn as a specimen as well. No file of the project changes.

## 6. Ask how settled it is

Read [grades.md](grades.md) first. Then name the areas you saw, places such as the shell, the lists or the charts, and topics such as motion, and go through them one by one. Take together those the user speaks of together.

Ask about consequences and not for a grade, in plain chat: "If the next chart looked quite different from these, would that be wrong, or would you want to see it?" Listen for which of the three grades the answer describes, then say it back with what it lets an agent do, so that the user can object. Keep their own sentence as the `reason`.

The grade that fits most of the project is the project's. An area gets its own only where the user said it differs.

Ask once what must hold whatever else changes. Those few things are the firm rules. "Nothing yet" is a good answer.

## 7. Write it down

1. **Keep what was there.** Copy the present document and `.claude/design.toml`, where they exist, to the scratchpad directory. They may hold uncommitted work, so git is no way back.
2. **Write the document** from the draft, as [document.md](document.md) says. Only what was settled goes in as settled. What was skipped or left undecided goes under Open questions. Use the user's words where they gave some.
3. **Write `.claude/design.toml`** as [the same reference](document.md#claudedesigntoml) says. Name no token file or shared part that does not exist yet: leave the key out until it does. `graded_on` changes only when the user gave a grade in this session. Claude Code may ask the user to allow a write under `.claude/`; tell them what it is for.
4. **Run `tomlctl design check`** and put right what it reports. A shared part it finds in no row needs its job, which the code usually shows.
5. **Show the change**: the path of the document, what is new or different in it, and each grade with the sentence behind it. Show the difference itself where a document existed before.
6. **Confirm** through the picker: keep it (recommended), or not yet, and end the question with "or pick Other and tell me what is off". Correct and check again until they keep it.
7. **Delete the draft** once they have confirmed, and only then. On "not yet", leave the files and the draft as they are and say that a later session goes on from there.

**A chosen value that the token source does not have.** The document never holds values, so a colour or size chosen in step 5 would be lost with the draft. Before the confirmation, list such values and what changing them would touch, and ask whether to change the token source now or leave it for a task. Changing it restyles every screen that uses the token, so do it only on their yes. Otherwise, and always when a plan called this session, write one line for each under Open questions: "Decided, not yet in the tokens: `surface-raised` becomes #f4f1ea." Whoever changes the token removes the line, and a plan makes a task of it.

If git ignores the document or `.claude/design.toml`, say so: other clones will not have them.

## A revision

Start from what changed since the grade was given, not from the beginning:

```bash
tomlctl design show
tomlctl design check
tomlctl design passages --outline
git log --oneline --since="<graded_on> 00:00" -- <document> ':(glob)<token-or-part-entry>'
```

Each entry of `tokens` and `parts` is passed as its own quoted `:(glob)` pathspec.

Read the document, look for new shared parts and new looks in the code, and hold what you find against the signs in [grades.md](grades.md#signs-that-a-grade-is-out-of-date). Then say in a few sentences what has moved, name the open questions that have come due, and ask what they want to work on.

Run only the steps that serve the answer. New references mean steps 2 to 5, a design that has settled means step 6, and a document that fell behind the code may need step 7 alone. Everything not reopened stays as written, the grades included.

## The short session a plan starts

The user is in the middle of planning something else, so keep it to a handful of questions.

1. Do step 1, no further than the plan's screens and the tokens and parts they would use.
2. Ask through the picker how much design to do now: a placeholder for now (recommended), the whole session, or not now. Say first what you found, and that a placeholder lets the screens be built and take a real design later. On "not now", write nothing and tell the caller. When the project has a document that was never declared, offer to declare that one instead of writing another.
3. For a placeholder, ask in plain chat how these screens should be to use, and then whether anything must hold whatever the design becomes. Leave out what the plan's own discussion has answered.
4. Write the page or two that [grades.md](grades.md#a-placeholder-document) describes, with the grade the user picked and their reason, by step 7.

Then hand back to the caller: the paths written, the grade, and any token or part the plan has to make first. The files go into the plan's own commit.

If the user warms to the subject, let the session grow into a full one.

## One area

When the caller names an area, find it by its `name` in `.claude/design.toml`, or else in the code, and say which files you take it to be. Read those, and the core passages of the document. Every step then keeps to the area: its references, its choices, its grade. What is learnt about the rest is told to the user and not written.

Its rules and parts go into the document where such things already stand, or under a heading of its own when there is enough to say. Its grade goes into its `[[area]]`, or needs none when it is now the same as the project's.

With no design declared yet, the project still needs a document and a grade of its own. Ask one question for that, how settled everything outside the area is, and write no more about it than the user said.

## Adding one accepted pattern

The user has already said yes to it, at a finished look or in so many words. The caller names the pattern, its job, its part if it has one, and where it is used. Ask nothing and write no draft. If a draft is there, leave it alone.

1. Run `tomlctl design check` and keep its output, to tell old problems from new ones. With no design declared there is nowhere to write it: tell the caller, and stop.
2. Read the passages it touches, with `tomlctl design passages`, and the part's source.
3. Write it where a reader will look for it:
   - **a shared part**: its row in "Choosing a part", and a short paragraph when people could confuse it with a part already there;
   - **a way of arranging things**: a sentence or two under Layout;
   - **a rule**, only when the user accepted it as one.
4. When the part's file matches no glob in `parts`, add its path there. Touch nothing else in `.claude/design.toml`: accepting a pattern is no change of grade.
5. Run the check again. A problem that was not there before is yours to put right.
6. Give the caller the paths you changed, to stage with the work that brought the pattern, and any older problem the check reports.

**A document with no "Choosing a part" table.** Do not start one with a single row, because the check would then report every other shared part as missing. Write the pattern as a short paragraph under Layout that opens with its name in bold, and tell the caller that the table is still to be written.
