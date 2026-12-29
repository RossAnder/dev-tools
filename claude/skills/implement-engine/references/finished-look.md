# The finished look

What you, the orchestrator, do for a milestone that holds surfaces: capture the old screens before its first launch, and stop once between its gate and its commit to show the user what was built. A milestone with `ui_states` goes by [visual.md](visual.md) instead, and never through here.

The builder and its critic have done the judging by the time you arrive ([surface-loop.md](surface-loop.md)). You bring it to the user honestly, once. You never judge a screen yourself, never have one polished before showing it, and never hold back a weakness because the page mentions it.

`<slug>`, `<id>`, `<scratch>` and `<runs>` mean what they mean in [run-milestone.md](run-milestone.md): the flow, the milestone, the session scratchpad and the flow's run directory. `<surface-dir>` is `.implement-runs/<slug>/ui/<id>/<surface>`, one folder for each surface. Run every command from the repository root. The capture command and its flags are the [`ui-capture`](../../ui-capture/SKILL.md) skill's.

## Contents

- [Where `plan next` sends you](#where-plan-next-sends-you)
- [Before the first launch](#before-the-first-launch)
- [After the gate](#after-the-gate)
  - [1. Capture what was built](#1-capture-what-was-built)
  - [2. Check it against what the critic read](#2-check-it-against-what-the-critic-read)
  - [3. The critic, only where the screen changed](#3-the-critic-only-where-the-screen-changed)
  - [4. Write and open the page](#4-write-and-open-the-page)
  - [5. Say what is weak](#5-say-what-is-weak)
  - [6. Ask once](#6-ask-once)
- [Record the answer](#record-the-answer)
- [Act on the answer](#act-on-the-answer)
  - [Checks of what the user declined](#checks-of-what-the-user-declined)
  - [Putting a version in or out by its patch](#putting-a-version-in-or-out-by-its-patch)
  - [When a later row edits a proved file](#when-a-later-row-edits-a-proved-file)
  - [Before the commit that follows a pick or a kept screen](#before-the-commit-that-follows-a-pick-or-a-kept-screen)
- [New patterns, before the commit](#new-patterns-before-the-commit)
- [What is committed](#what-is-committed)

## Where `plan next` sends you

| `step` | Start at |
|---|---|
| `before` | [Before the first launch](#before-the-first-launch). An open `before:<id>` run of a dead session is abandoned first, and its capture taken again |
| `look` | [After the gate](#after-the-gate), from its first step. Nothing is lost by taking it again: a round already read stays read |
| `change` | [Act on the answer](#act-on-the-answer). The user has answered and the rows are not minted. Their words are in the newest `[[look]]`; do not ask again |
| `commit` | [New patterns, before the commit](#new-patterns-before-the-commit), then [finish.md](finish.md), step 8 |

## Before the first launch

Once a worker has edited the tree, the old screen can no longer be captured. So this comes before the milestone's first launch, on the clean tree the pre-flight has just checked. Planning captures today's screen by the same rules, and says only what differs there ([ui-directions.md, step 8](../../plan-engine/references/ui-directions.md#8-todays-screen)).

```bash
tomlctl plan surface list --slug <slug> --milestone <id>
```

Take every surface with `replaces`, and of its `states` those whose `name` the capture command prints under `--list`. A state it does not print is new and is left out: that is no fault. When no such state is left on any surface, record that and go on to the launch:

```bash
tomlctl plan run skip --slug <slug> --step before:<id> --reason '<why>'
```

Do the same, and capture nothing, when a row of this milestone has already edited the tree: a half-changed screen must never pass for the old one. The look then says that nothing was compared with the old screen.

Otherwise open the one run that covers them all, and dispatch the `verification` agent once, one-shot:

```bash
tomlctl plan run start --slug <slug> --step before:<id> --session "$CLAUDE_CODE_SESSION_ID"
```

```text
keep_going: true
commands:
- <capture command> --out <surface-dir>/before --only <state> --only <state>
- <capture command> --out <surface-dir>/before --theme <theme> --only <state>
```

There is one command for each surface, and one more for each further theme its states name. `--only` takes the plain name. Add a `timeout:` only when the project says its capture is slow.

Then check that each surface's capture is whole. A state is named here as it was captured, `<state>`, or `<state>+<theme>` for a theme that is not the project's first:

```bash
tomlctl capture check --dir <surface-dir>/before --state <state> --state <state>
```

Only a `missing` or `unreadable` fault counts. Whatever else it reports is what was wrong with the old screen, and is nobody's task, although the command exits 1 on it.

- **Whole**: `tomlctl plan run finish --slug <slug> --step before:<id>`, and go on to the launch.
- **Not whole**: capture once more, with a larger `timeout:` after a timeout. If it fails again, finish the run with `--outcome failed` and ask, since after the launch it is too late: "Stop here", so that the capture can be put right first, or "Go on without it", which loses the comparison with the old screen. The second is recorded with the `skip` above, and what was captured stays.

## After the gate

### 1. Capture what was built

For every surface but one whose newest answer is `keep-old`, remove `<surface-dir>/final`, so that no picture of an earlier look is left in it, and capture **every** state of the surface once into it. The dispatch is the one above, with `--out <surface-dir>/final`. A surface that landed at an earlier look is captured too, since a change to a shared part may have reached it.

A command that times out is run once more with a larger `timeout:`.

### 2. Check it against what the critic read

```bash
tomlctl plan next --slug <slug> --get surfaces
```

For each surface it prints which version `landed` and so stands in the tree, the `other_version` the user may take instead, and the round that `judged` the landed one last, by the rules of [plan-next.md](../../tomlctl/references/plan-next.md#the-version-that-landed). Compare with `judged`:

```bash
tomlctl capture check --dir <surface-dir>/final --state <state> --must-fit <state> --against <surface-dir>/round-<judged>
```

Name every state by `--state`, or by `--must-fit` when the surface marks it `must_fit`. Leave `--against` out when `judged` is `null` or the surface is not listed: no critic read what stands in the tree.

| The report holds | It is |
|---|---|
| an entry under `breaks` | A blocker, whether or not a critic saw it |
| a `covered` or `did-not-fit` fault | Something wrong on the screen. It blocks when the critique lists it, and is told either way |
| any other fault | A fault of the capture alone. Tell it, and mint no fix row for it |
| a state missing from `unchanged` | A screen the critic has not read: step 3 |

**When a surface has no capture at all**, there is nothing to show, and `plan page` refuses. Ask nothing, mint nothing, leave the milestone uncommitted, and report what the capture command said. The next invocation comes back to this step.

**When the user has already landed exactly this.** A gate that had to run again after a landing brings you here once more. If the newest look is `land` and `unchanged` names every state of every surface that landed, the answer still holds: record the same look again, with the same `blockers` and `backlog` and a `why` that says so and repeats their words, and go on to the commit without asking.

### 3. The critic, only where the screen changed

For a surface whose every state is `unchanged`, open nothing: its critique stands. For one whose capture changed, open the one round there is for it. `<n>` is how many of the milestone's looks so far asked for a change of any surface, 0 at the first:

```bash
tomlctl plan critique open --slug <slug> --milestone <id> --surface <surface> --round after-<n>
```

Invoke the `ui-critique` skill once per reading and read the round, exactly as [surface-loop.md](surface-loop.md), step 5, has the builder do it, its second chance, `--partial` and a critic that cannot be started included. Whatever `next` says, build nothing: this round tells the user, and starts no further one.

- **"is read already"** means that nothing changed since an earlier session read it. Take its `critique.json`.
- **"no round before it is read"** means that the builder had no critic. The surface goes to the look with none.
- **Any other refusal**, such as a capture that is not whole: go on with the critique there is, and say which states it never saw.

Where some states stayed `unchanged`, this round speaks of the others alone. Its critique keeps the word on the whole surface, `dull` with its `bolder` move among it, from the round named in `carried`: tell that word, and never one of your own from the new notes. A builder's round 2 or `change-<n>` has a new word instead, on the states in `judged_on`.

**This critic is the least blind of all.** Started from the conversation, it is handed every message of the user in this session, their answers to questions included, besides the project's CLAUDE.md, the memory index, and the names of changed files with the latest commit subjects. Step 5 looks for what it learned from them. Never start it again for that, and never ask the user to hold anything back.

After a round is read, print `surfaces` again and go by that from here on: a blocker it found leaves `other_version` `null`.

### 4. Write and open the page

```bash
tomlctl plan page --slug <slug> --milestone <id> --kind finished
```

One page holds all the surfaces of the milestone: each finished screen beside the old one, and beside the other version where `other_version` names one, the critic's word, what blocks, the builder's departures and the new patterns. Open the printed `path` in the user's browser from disk, and give its full path in the chat. Never publish it or upload anything from it.

### 5. Say what is weak

The user should know the worst before they open the page. Write this in the chat, ahead of the question, surface by surface, in plain words and in this order. Leave out a line that has nothing to say, except the critic's word, which every surface gets.

| Say | From |
|---|---|
| **What blocks**: the state, the rule, must-have or break, and what it looks like | `blockers` of the critique, and the check's `breaks` that are not among them |
| **The critic's word**, in a sentence of its own. "The critic calls it dull" is said in those words, with the bolder move it named. Not dull is said too, with what is particular to the surface. When `dull` is `null`, the critic did not judge the whole, and that is said. When `judged_on` leaves out a state the old screen had too, name the states it was judged on. When the critic had learned which screen is new, "it was not blind" is said with its word | `dull`, `bolder`, `particular`, `judged_on`, and the critics' notes, below |
| **Whether it is worse than before**: that the critic would rather have the old screen, when it says so of the whole, and each state that is worse, by name with the reason. That no state is, or that nothing was compared, is said too, but never "no state is worse" alone when the old screen is preferred | `against_old`, which is `worse` when the old screen is preferred, and `worse_states`, `null` when the comparison was not heard. After round 1, a state whose own `against` is `worse` is worse than the build before it, which is told as that |
| **Each part called `forced`, `needless-new` or `wrong-job`**: the part, the one the critic would put there, and the builder's answer, or that it gave none | `parts`, and the deviation that names the part |
| **What the builder changed from the direction** | The other `deviations` of its attempt |
| **Each new pattern by name**, with its job, and that landing the surface writes it into the design document | `new_patterns` of its attempt |
| **That there are two versions**, for a surface whose `other_version` is not `null`: which one the critic prefers and why, and the other version's own new patterns and departures | Below |
| **What was not judged**: a round read with `--partial`, no critic at all, a state the critic never saw, a fault of the capture | `unread`, and steps 2 and 3 |

The critique is the `critique.json` of the round now printed as `judged`. The builder's attempts are read by one call; the newest of each row that builds the surface counts:

```bash
tomlctl items list .claude/flows/<slug>/plan.toml --array attempt --where milestone=<id> --select task,deviations,new_patterns --lines
```

**Was the critic blind?** Look in its notes of every round whose word you tell, the builder's own rounds included: the round `judged`, each round its word on the whole, a state or a part is `carried` from, and round 2 when you tell which version it prefers. Neither the critique nor the page shows it, and the builder's note alone does not reach the user:

```bash
grep -l '^## Seen by mistake' docs/flows/<slug>/notes/run/ui-<id>-<surface>-<round>-<reading>.md
```

When it names a note, read that section, and say in the chat, with the word it bears on, that the critic was not blind and what it had learned. Its word is then worth less, and its blockers stand, since each has evidence of its own. Ask nothing about it, and start no critic again.

**Two versions of a surface.** The user picks which lands, so tell them of both:

- **Which one the critic prefers** is `against` in `<surface-dir>/round-2/critique.json`, whichever version is in the tree: `better` is round 2, `worse` is round 1, `no-difference` is neither, and `null` means that it did not compare them. The reasons are the `why` of its `states`. Name the versions as the page shows them, never by their rounds.
- **The other version's new patterns and departures** are under `## The other version` in the builder's note, `docs/flows/<slug>/notes/run/task-<row>.md`. After an earlier `other-version` it is the other way round: the block of that note speaks for the version passed over, and the newest look that answered `other-version` for the one in the tree.

End with what you would do and why. With two versions, say which one you would land, from the surface's job and the design document. That the critic prefers one is no reason: its preference is often not the user's. When the critic calls a surface dull or a state worse, say which change you would ask for: a page that is correct and dull is not finished because nothing blocks it.

### 6. Ask once

One question through the picker covers the whole milestone, by the `dialogue` skill. Its text ends "or pick Other and say what to change", and says that a surface they do not mention lands.

| Option | When it is there | Its description says |
|---|---|---|
| **Land it** (Land them all) | Always | What it accepts: each standing blocker, which goes to the backlog, and each new pattern, which goes into the design document |
| **Take the other version** (Take the other versions) | `other_version` is not `null` for a surface of this look | Which surfaces change over, that the rest land, that the checks run again, that no second look follows, and which new patterns of that version go into the design document |
| **Keep the old screen** (Keep the old screens) | A surface of this look has `replaces` | Which surfaces go back, that the new ones land, and that the milestone is then committed with no second look |
| **Not now** | Always | The milestone stays uncommitted and is shown again next time |

Four options are the most the picker takes, so add no other. Mark "(Recommended)" only on what you recommended in step 5. When that was a change, no option carries it.

Read the answer generously: "land it, but Shelf is not a pattern" lands. Everything the page and the chat already settle is settled: no question about the patterns, the parts or the blockers follows. An answer that is dismissed, empty or "Not now" records nothing, and the report says the look is pending.

## Record the answer

**A blocker that lands standing goes to the backlog first**, since the record needs the item's id. Check and mint one `defect` for all of them by [finish-reentry.md](finish-reentry.md), "Sort what the run raised", without raising it: the user has just ruled on it. `problem` says what is wrong in which state, and `value` that the user landed it as it is. When the check finds an open item for the same thing, record the repeat on it and take its id.

Then stage the payload with the Write tool at `<scratch>/look-<id>-<n>.json` and record it, before you mint any row:

```json
{
  "answer": "change",
  "why": "library: the count should not shout. detail: keep the old one",
  "backlog": "",
  "surfaces": [
    {"id": "library", "answer": "change", "word": "no longer dull; the shelf carries it", "blockers": []},
    {"id": "detail", "answer": "keep-old", "word": "dull", "blockers": ["detail-01: the table runs past the window"]}
  ]
}
```

```bash
tomlctl plan run look --slug <slug> --milestone <id> --json @<scratch>/look-<id>-<n>.json
```

- `answer` is `land` when every surface named lands, and otherwise `change`, also when one only keeps the old screen or takes the other version.
- A surface's own `answer` is `land`, `change`, `keep-old`, or `other-version` when the user took the version printed as `other_version`. That one needs both `departures` and `new_patterns`, those of the version taken, as step 5 found them, with `[]` for none. Its `word` is the critic's on that version. Record it once for each pick: recorded again, it takes the pick back.
- `why` is the user's own words, whole, or the picked option's label. With several surfaces, say which words belong to which: a later session mints from this field.
- `word` is the critic's word in one line, with "it was not blind" when that was so, and left out when no critic read the surface. `blockers` lists what stands, `[]` for nothing.
- For any other answer, `departures` and `new_patterns` come by themselves from the builder's note, or after a pick from the look that made it. Give `new_patterns` only when the user refused one, with those they accepted.
- A surface that landed, went back or changed over at an earlier look is left out, unless its screen changed since and was shown again.

Record one look for each time the user answered, and never a second for the same answer.

## Act on the answer

| Answer | What follows |
|---|---|
| Every surface lands | [New patterns](#new-patterns-before-the-commit), then [finish.md](finish.md), step 8 |
| A surface is to change | One row for it, below. Launch, gate, and this look again |
| A surface takes the other version | One row for it, below. Launch and gate; then, when no surface was to change, [the screens once more](#before-the-commit-that-follows-a-pick-or-a-kept-screen) and the commit, and otherwise the look, for the changed ones |
| A surface keeps the old screen | One row for it, below. Launch and gate; then, when no surface was to change, [the screens of the others once more](#before-the-commit-that-follows-a-pick-or-a-kept-screen) and the commit, and otherwise the look, for the changed ones |

Every row is minted with `tasks add-many`, in the shape and with the `needs` of [replan.md](replan.md), "New tasks". Its `reason` opens `look <id> round <n>: `, with `<n>` counted anew: the looks of the milestone in which any surface was answered `change`, the one just recorded included. That is 0 when this and every earlier look only landed screens, kept old ones or took other versions.

```bash
tomlctl items list .claude/flows/<slug>/plan.toml --array look --where milestone=<id> --select at,surfaces --lines
```

Then go to [run-milestone.md](run-milestone.md), step 3.

**Change: one row per surface**, however many things the user named for it.

- `spec.surface` names the surface. With the `reason`, that gives its builder the one round `change-<n>`, judged beside the `final/` the user saw.
- `spec.outcome` holds the user's words as they said them, and nothing you make of them: no pixel value, part or layout they did not name.
- `files` are those of the rows that built the surface, and any other file the change plainly needs, such as the tokens. `constraints`, `design`, `executor` and the checks still true of the surface are copied from the row that built it.
- A check the user's words make untrue also comes off the rows that built the surface, or the gate goes on running it: re-issue their `accept`, as [below](#checks-of-what-the-user-declined).
- When the words go against a must-have the surface records, bring the record in line first with `tomlctl plan surface set`, or the critic will block what the user asked for.

**Take the other version: one row per surface**, which swaps the two versions.

- `spec.outcome` says which version the tree holds afterwards, in words, and that nothing of the other is left.
- `spec.means` has the worker take out the patch of `other_version` and put in that of `landed`, by the commands below.
- `spec.accept` proves it by `git apply -R --check <surface-dir>/round-<landed>/changes.patch`, with the same `--exclude` flags as the command that put the patch in.
- A check true only of the version taken out also comes off the rows that built the surface, or the gate goes on running it: re-issue their `accept`, as [below](#checks-of-what-the-user-declined).

**Keep the old screen: one row per surface**, which takes the surface's change out again.

- `spec.outcome`: a file no other row of the milestone edits goes back as `HEAD` has it, and one that `HEAD` does not have is deleted. A file another row edits too loses only this surface's own hunks. A fix row minted for the surface's own rows is no other row here.
- `spec.means` has the worker take out the patch of `landed`, by the first two commands below.
- `spec.accept` proves the files that go back whole by `test -z "$(git status --porcelain -- <file> <file>)"`.

A token or a shared part another row made for the surface stays. Say so in the report when nothing uses it now.

Two things the rows that built the surface still hold are put right in the same turn as the mint:

- **Their checks**, or the gate fails on what the user declined: re-issue their `accept`, as [below](#checks-of-what-the-user-declined).
- **The backlog items they close**, or the commit resolves a fault of the old screen that is there again: give back each one that only this screen settled, by [in-a-flow.md, section 5](../../backlog-capture/references/in-a-flow.md#5-give-back-the-items-of-a-removed-row), with the user's answer as the reason.

### Checks of what the user declined

A row that built the surface stays `done`, and the gate still runs its `accept`. Read each such row, those of the surface's own fix rows included:

```bash
tomlctl tasks show <n> --slug <slug> --with spec
```

Where an entry is true only of what the user turned down, such as a test that goes with the screen, re-issue the row's `accept` whole without it, through "The audited update" of [replan.md](replan.md). When none is left, give the row the `accept` of the row you mint for this answer, since a spec with no accept is a `plan/spec-no-accept` error. Change nothing else on it, its status least of all.

### Putting a version in or out by its patch

The row that takes the other version and the one that keeps the old screen are minted alike:

- They carry **no** `surface` key, so they run no loop and open no round.
- `files` are those of the rows that built the surface, the ones they created included. List who else holds each, by the holder query of "New tasks".
- The versions are those of `tomlctl plan next --slug <slug> --get surfaces`, read **after** the answer is recorded. A pick counts from that moment, so `landed` is then the version the user picked, and `other_version` the one still in the tree until the row is done. Both always name a round with a patch. `judged` may be an `after-<n>`, which has none: never give a row that one.
- `spec.means` holds the commands as one `required` entry, with every path written out. The worker may use `git apply` on the patches its means name and on nothing else, and it does not read this page.

To swap, all four commands. To keep the old screen, the first two, on the patch of `landed`:

```bash
git apply -R --check --exclude='<file>' <surface-dir>/round-<other_version>/changes.patch
git apply -R --exclude='<file>' <surface-dir>/round-<other_version>/changes.patch
git apply --exclude='<file>' <surface-dir>/round-<landed>/changes.patch
git apply -R --check --exclude='<file>' <surface-dir>/round-<landed>/changes.patch
```

**What is left out.** A patch holds a file's whole difference from `HEAD`, so also what every row that edited it earlier did. Leave out with `--exclude`, and have edited by hand:

| Row | Files left out |
|---|---|
| Swap | Each one another row, a fix row included, has changed since the patches were saved. What was there before is in both patches and survives the swap |
| Old screen | Each one another row of the milestone edits, before or after, and each one a fix row of the surface's own has changed since the patch was saved |

- Use no `--exclude` when there is no such file. It takes a pattern, so escape `[`, `]`, `*` and `?` in a name: `--exclude='src/\[id\]/page.svelte'`.
- For each file left out, `spec.outcome` names the other row and what of it has to stay, and `spec.means` says where the text comes from: the file's hunks in the patches, and `git show HEAD:<file>`.
- Each such file another row shares gets an accept entry of its own: a search that finds what the other row added, and no longer finds what belongs to the version taken out.

**What else the means say:**

- A worker started again on a swap looks first how far it got: when the fourth command passes, the swap is done, and when `git status` shows neither version in the files that were not left out, it goes on from the third.
- When the first command fails, a file it names was changed after the patch was saved. Nothing in the tree has changed yet: return `failed` naming those files, and save no patch again. The orchestrator then re-specifies the row with each of those files left out by `--exclude` and edited by hand, as above.
- When the third command fails, put the version that was in the tree back with `git apply` and the same flags, and return `failed`.
- The version a swap puts in may never have been through a task check. When the row's own check changes one of its files, save that round's `changes.patch` again and run the check again. Write the command out, with every file the patch names, as [surface-loop.md](surface-loop.md), step 4, has it.

Every accept entry has `kind = "forward"` and `run_by = "worker"`. A surface `plan next` does not list has no patch saved, so every file of the row that keeps its old screen goes back by hand. No worker can edit a picture or a font by hand: keep one that no patch can bring back out of the row and its proof, and name it to the user in the report.

### When a later row edits a proved file

The proof of a swap (`git apply -R --check`) or of a kept old screen (an empty `git status`) holds only until another row edits a file it covers, and the gate runs it again after that edit. So when you mint a later row that holds such a file, a gate fix row or a `change` row, re-issue the `done` row's `accept` in the same turn, through "The audited update" of [replan.md](replan.md), with that file left out: by one more `--exclude='<file>'` in the patch check, or by dropping it from the `git status` list. The same goes for any other row given that proof. When no file would be left, put in its place a search for what the kept version holds.

### Before the commit that follows a pick or a kept screen

This comes once `plan next` prints `commit`, when the milestone's newest look took another version or kept an old screen. The rows for that and the gate have run since the user looked, and either may have changed a screen they landed. So take every surface whose newest answer is `land` or `other-version`. One that keeps its old screen is not looked at again.

Capture their `final/` again, as in [step 1](#1-capture-what-was-built), and compare each with the pictures the user saw:

```bash
tomlctl capture check --dir <surface-dir>/final --state <state> --state <state> --against <surface-dir>/<seen>
```

| Newest answer | `<seen>` |
|---|---|
| `other-version` | `round-<landed>`, the picked version's own round. Never `judged`, which may be an `after-<n>` |
| `land` | `round-<judged>` |
| `land`, with `judged` `null` or the surface not listed by `plan next` | `seen`: no round holds the pictures, so move the `final/` of the look to `<surface-dir>/seen` before you capture, in place of an older one |

Only `unchanged` counts: the user has seen whatever else it reports.

- **Every state is `unchanged`**: go on to the commit, and ask nothing.
- **One is not**: that is a screen the user has not seen. Take the look again from [step 2](#2-check-it-against-what-the-critic-read) for that surface alone, on this capture, and say first which states changed since they answered.
- **There is no capture**: leave the milestone uncommitted and report what the capture command said, as in step 2.

## New patterns, before the commit

Once `plan next` prints `commit`, and before anything is staged, read the looks of the milestone. When the newest look took another version or kept an old screen, [look at the screens that land once more](#before-the-commit-that-follows-a-pick-or-a-kept-screen) before you write anything. Then take each surface whose newest answer is `land` or `other-version`, and write every name in its `new_patterns` that the design document does not hold yet. This also covers a surface that landed beside one that kept the old screen, where no further look brings you here.

For each, invoke the `design-language` skill in its mode for adding one accepted pattern. Name the pattern, its job, its part and where it is used, from the builder's note, under `## The other version` for one the user picked. It asks nothing. It gives back the paths it changed: add them to both path files of the milestone's work commit ([finish.md](finish.md), step 10), since no row owns them. With no design declared there is nowhere to write a pattern; the report names it instead.

## What is committed

The critic's notes, `docs/flows/<slug>/notes/run/ui-<id>-<surface>-<round>-<reading>.md`, are records of the run and go in the flow-store commit with the run notes. Captures, rounds and pages stay under `.implement-runs/`, which is never committed: copy none of them into `docs/`.
