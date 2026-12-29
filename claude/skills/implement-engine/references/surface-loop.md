# The builder's critic loop

How the worker whose task builds a surface works: build it, see every state of it, hear a fresh critic at most twice, and make a dull page bolder rather than tidier. All of it happens inside the one task, before the gate runs. A task whose view has no `## Surface` section never reads this file.

Every path below is one your view prints: `<round-dir>` is the folder of the round you are in, from **Capture folders**, and `<id>`, `<surface>` and `<round>` are the milestone, the surface and that round's name. Run every command from the repository root. The records and flags are [plan-critique.md](../../tomlctl/references/plan-critique.md)'s, and the capture command's contract is the [`ui-capture`](../../ui-capture/SKILL.md) skill's.

## Contents

- [What you are free to change](#what-you-are-free-to-change)
- [Which rounds you have](#which-rounds-you-have)
- [1. Read and look](#1-read-and-look)
- [2. Start from the patch](#2-start-from-the-patch)
- [3. Build, capture, look](#3-build-capture-look)
- [4. Save the round](#4-save-the-round)
- [5. Ask the critic](#5-ask-the-critic)
- [6. Act on `next`](#6-act-on-next)
- [7. Land the round `keep` names](#7-land-the-round-keep-names)
  - [A round you give up](#a-round-you-give-up)
  - [Before you finish](#before-you-finish)
- [8. The note](#8-the-note)
- [When you are a restart](#when-you-are-a-restart)
- [When something outside your task is broken](#when-something-outside-your-task-is-broken)

## What you are free to change

**The picked direction is a starting point, whatever a decision binding your row says of it.** Nobody compares your build with it. What holds you is, in this order: the design document's passages, the must-haves, and the job. Improve on everything else, and name what you changed.

- **The grade your view prints sets what may vary and where looks come from.** [grades.md](../../design-language/references/grades.md) has the table: read your grade's column before you build. With no grade, work as under `placeholder`, from the tokens and shared parts the project has.
- **Every look goes through a token or a shared part.** When a value is wrong, change which token or part carries it. Never nudge one by hand.
- **Take the part that fits what the person is doing.** Forcing a shared part into a job it was not made for and making a new one where a shared one serves are equal faults. The view's **Parts** table is the plan's choice: depart from it when the screen shows it wrong, and say so.
- **A design choice is never a question to the user**, and never a gap that fails or parks the task. The document, the must-haves and the critic settle it. What they leave open you decide, and report in your note for the finished look.

A page that is correct and could belong to any app has failed as surely as a broken one.

## Which rounds you have

| Your view lists | You have |
|---|---|
| Rounds `1` and `2` | Round 1, and round 2 only when round 1 asks for it or you want to act on what it said |
| Round `change-<n>` | That one round in place of rounds 1 and 2. The user saw the finished screen and asked for this change: their words are in the task, and what they saw is in `final/` |

There is no other round, and one that has been read never opens again.

## 1. Read and look

Read the whole Surface section, then open with the Read tool every picture it names: the direction, every state under `before/`, and in a `change-<n>` round every state under `final/`. A `.txt` grid is a picture too. When a `notes.md` lies beside the patch, it holds what the drafter learned.

Before you edit, say to yourself in one sentence what somebody comes to this surface to do, and what the page is built around because of it.

## 2. Start from the patch

Only when the surface names a patch, the round is `1`, and your files hold no earlier attempt's edits:

```bash
git apply --check --include='<file>' --include='<file>' <patch>
git apply --include='<file>' --include='<file>' <patch>
```

- Give one `--include` for **every** file of your task and for nothing else.
- `--include` takes a pattern, so escape `[`, `]`, `*` and `?` in a name: `--include='src/\[id\]/page.svelte'`. A pattern that matches nothing is skipped in silence and still exits 0, so look at `git status --porcelain -- <files>` afterwards.
- Never add `--index`, `--cached` or `--3way`: they write git's own state.
- When `--check` fails, the tree has moved on since the direction was drawn. Apply the files that pass and build the others by hand, with the patch as reference.

Read the rest of the patch as reference and do not apply it: its changes to tokens and shared parts belong to other rows, which may have made them already and differently. Use what the tree holds now. A token or part you need, that no file has and that belongs in a file you do not hold, goes in your one request under **Asking the orchestrator**.

## 3. Build, capture, look

Build the surface. Then go round this step as often as you need, always into the same `<round-dir>`. It costs no round until step 5.

1. **Capture every state** with the capture command your view prints:

   ```text
   <capture command> --out <round-dir> --only <state> --only <state>
   ```

   `--only` takes the plain name. A state your view gives a theme needs `--theme <name>` as well, in one run per theme. Give the Bash call a `timeout` of 600000, and when the harness moves it to the background, wait for it to end before you read anything.
2. **Capture a few sizes between the declared ones**, when `.claude/ui-capture.toml` has `sizes = true`: the fullest states again with `--size <width>x<height>`, at two or three sizes where the arrangement has to give way. These stay in the folder for you, and the critic never gets them.
3. **Check it**, with `--must-fit` for each state the view says must fit its window:

   ```bash
   tomlctl capture check --dir <round-dir> --must-fit <state>
   ```

   It exits 1 while `faults` or `breaks` holds anything. Correct what it shows in your own files, by the arrangement, a part or a token. Mark a layer that is meant to lie on top as the `ui-capture` skill says. `evidence` blocks nothing.
4. **Look at every state yourself**, with Read, and at the sizes between. The check has done the measuring, so do not hunt for pixels. Ask instead: does the thing the person came for come first? Cover the name and the data: could this be any app's page? Is each part the one this use needs? Does the emptiest state, and the fullest, still make sense?
5. **List the literal looks** over each of your task's files, before every critic call:

   ```bash
   tomlctl design looks --path <file>
   ```

   Move each one it lists into a token or a shared part. It is refused in a project that declares no design home, and there is then nothing to list.

After your last edit, capture every state once more, so that the pictures show the tree as it is.

## 4. Save the round

Straight after that last capture, before any other edit:

```bash
bash "${CLAUDE_CONFIG_DIR:-$HOME/.claude}/skills/ui-capture/scripts/save-patch.sh" <round-dir>/changes.patch '<file>' '<file>'
```

- The script is there, or failing that at `claude/skills/ui-capture/scripts/save-patch.sh` in the repository.
- Name every file of your task that is in the tree or that you deleted: changed, new and deleted ones alike, and no others.
- It exits 0 only when the patch is saved and can be taken back. Otherwise it says what is wrong: put that right and save again before you go on.

Never write a patch by hand.

## 5. Ask the critic

```bash
tomlctl plan critique open --slug <slug> --milestone <id> --surface <surface> --round <round>
```

It prints `readings`, one or more, each with an `args` line. For **each** one, invoke the `ui-critique` skill with that line exactly as printed, one after the other, and wait for each. Add nothing to the line: the critic is not to know which candidate is yours, what you tried or what you hope for.

The skill's reply is often empty and never the verdict. Read the round instead:

```bash
tomlctl plan critique read --slug <slug> --milestone <id> --surface <surface> --round <round>
```

- **`next` is `reread`**: a note is missing or cannot be used. Invoke the skill once more for each reading under `unread`, and read the round again. If one is still unread, add `--partial` to go on with the readings there are, and say so in your note. If even that prints `reread`, no critic was heard: go on as below, as when none ran.
- **`readings` is empty**: no state looks different from the build before, and `stands` names the round whose critique still holds. The round is not used up. Go back to step 3 if you meant the change to show; otherwise do not read this round, and [give it up](#a-round-you-give-up), as step 7 says.
- **The skill's own text comes back** (it opens "Check first that you are the critic"), or the skill cannot be started: this harness starts no critic. Stop calling it. Do not take the critic's part, answer its questions or write its note. Your build stands as captured, there is no further round, and your note says that no critic ran.

You may read the critics' notes once the round is read, for what the object leaves out. Never edit one.

**Was the critic blind?** Besides its line, a critic you start is handed the project's CLAUDE.md, the memory index, and the names of changed files with the subjects of the latest commits. None of the user's messages and nothing of your own task was found in what one was handed. A critic that learned all the same which candidate is new says so in its note, and `read` does not pass that on. So once the round is read, look in the note of each reading:

```bash
grep -l '^## Seen by mistake' docs/flows/<slug>/notes/run/ui-<id>-<surface>-<round>-<reading>.md
```

When it names a note, read that section. Go by `next` as before, never start a critic again for it, and say in your note that the critic of that round was not blind, and what it had learned.

## 6. Act on `next`

| `next` | Do |
|---|---|
| `bolder` | Make a **second version**, then go through steps 3 to 5 as round 2 |
| `fix` | Clear the `blockers`, and take what else you agree with, then steps 3 to 5 as round 2 |
| `done` | Go on to step 7 |
| `stop` | Go on to step 7 with the blocker standing. The finished look settles it |

**`bolder` asks for another page, not a better-kept one.** Build it around the one move `bolder` names, or a better one of your own. It changes the arrangement, the emphasis or a part. Spacing, colour or a tidier edge is not a second version. Clear any blocker in it too. Where the critic preferred the old screen, `states` says what the person could do there and cannot do in yours. Be brave: round 1 is saved, and when it had no blocker and the new version turns out worse, `keep` goes back to it. When nothing blocks either, the user sees both versions at the finished look and picks which lands, whatever the critic prefers. So a second version is no gamble against the first.

**A part called `forced`, `needless-new` or `wrong-job`**, by one reading or by all, is answered while you have a round left: use the part `instead` names, or keep yours and say why in the note.

**A remark is taken or declined**, with a reason. The critic outranks nobody: where a remark or a move goes against the design document or a must-have, those win, and that is your reason. A blocker under `refused` does not block.

**What was judged is what lands.** After the last round you open, change nothing on the surface. When round 1 says `done` and you still want to act on a remark or a part, that is round 2; when it is not worth a round, decline it. After round 2 or `change-<n>` no round is left, so a remark you agree with is named in the note and not built.

## 7. Land the round `keep` names

When `keep` is the round you are in, the tree already holds it. When round 2 says `keep` is `1`, put round 1 back from its patch:

```bash
git apply -R --check <round-2-dir>/changes.patch
git apply -R <round-2-dir>/changes.patch
git apply <round-1-dir>/changes.patch
git apply -R --check <round-1-dir>/changes.patch
```

- When the first line fails, a file has changed since round 2 was saved. Save round 2's patch again as in step 4 and start over. No other failure is a reason to edit a patch.
- When the third fails, put round 2 back with `git apply <round-2-dir>/changes.patch`, and say in the note that round 1 was to land and did not.
- The last line proves that round 1 is what the tree holds. Its capture is already there, so take no new one.

### A round you give up

When `open` printed no readings and you leave it at that, the tree goes back to the version whose critique stands. The pictures are the same, but the code is not, and no critic was asked about yours.

1. **Find the version.** It is the round `stands` names, unless that is an `after-<n>`: a capture of a version, with no patch of its own. Then read `previous` in the `critique.json` of `round-after-<n>/`, beside your `<round-dir>`, and go on from round to round until one is not an `after-<n>`. `<version-dir>` is that round's folder.
2. **Look for work that is not yours.** Compare `<version-dir>/changes.patch` with `<round-dir>/changes.patch`. Every difference should be an edit you made in this round. One that is not is another row's, such as a fix made after the version was saved, and the version's patch would lose it. Leave each such file out with `--exclude='<file>'` in every command below, with the name escaped as in step 2 of this page, and take your own edits out of it by hand.
3. **Swap** with the four commands above, `<round-dir>` in the place of round 2 and `<version-dir>` in the place of round 1. What is said there of a command that fails holds here too.
4. **Remove the patch of the build you gave up**, only once the last of the four has passed:

   ```bash
   rm <round-dir>/changes.patch
   ```

   While that patch is there, the build counts as the one that landed. Remove nothing else in the folder.

When the version cannot be put back, or has no patch, the tree keeps your build and `<round-dir>/changes.patch` stays. Say so in the note. Otherwise the version is the round that landed, and the note says which round you gave up.

### Before you finish

Whichever round landed, run the task check as **Checks** says. A correction it needs must leave the screen as it was judged; when one cannot, make it and say in the note that the critic never saw it.

**Keep both versions fit to land.** The user may take either, and each goes in or comes out by its patch:

- When the task check changed a file, by its formatter or through a correction of yours, save the patch of the round that landed again, as in step 4, into that round's own folder. Its last proof, `git apply -R --check`, has to pass on the tree you leave.
- Touch nothing else in either round's folder: the pictures and the critique stay as they were judged, and so does the patch of the version that is not in the tree.

The task is `done` with a blocker standing after its last round, dull, or worse than before, so long as its other checks pass. Say it plainly: the user sees it at the finished look.

## 8. The note

The run note's block carries what the finished look shows the user, so write these for a reader who sees the screen and not the code:

```toml
new_patterns = ["Shelf"]

[[deviations]]
what = "filters moved into the heading"
why = "the shelf needs the full width"
means = "the picked direction"

[[deviations]]
what = "Card kept for each title"
why = "the critic calls it forced; the cover is what people recognise a book by"
means = "the critic's verdict on a part"
```

- **`new_patterns`** goes at the top of the block, beside `files_touched`: the name of each part or pattern you made that the document has no part or rule for, as its file's stem where it has a file. In the prose, say what job it does that no shared part does, and under `forming` propose its row for "Choosing a part".
- **`[[deviations]]`**: one for each departure from the direction or from the view's **Parts** table, and one for each part the critic called other than right in the round that lands. That answer must use the part's name exactly as the critic gave it, since the page finds it by the name.

In the prose, under `## The surface`:

- the rounds you opened, what `next` said in each, and which round landed;
- each remark declined, with the reason;
- each blocker that still stands, each state worse than before, and whether it is still called dull;
- the design choices you made that nothing settled;
- each round whose critic was not blind, by the look in step 5 at the notes of every round you opened, with what it had learned;
- a reading that stayed unread, or that no critic ran, or that there was no capture.

**When you made two versions**, the block speaks only for the one in the tree. Tell of the one that is not under a heading of its own, `## The other version`, since the user may take it and its patterns then go into the design document:

- its round;
- each new pattern by name, with the job it does and, under `forming`, its proposed row, or that it has none;
- each departure, and each answer to a part the critic called other than right, with the same `what` and `why` as in the block, or that there is none.

## When you are a restart

The round is read from the disk, never from memory. Take the first line that is true, with your latest round first:

| In the round's folder | You are |
|---|---|
| `critique.json` | Past step 5. Run nothing on it again: take `next` and `keep` from the file and go on at step 6. Before you land anything, make sure it is not landed already: the last command of step 7 passes, and nothing of round 2 is left in `git diff` |
| `key.toml` | In step 5, laid out. Run `open` again, which keeps every note on the same pictures, then `read`, and invoke the skill only for the readings under `unread`. A reading that has no note yet has not had its second chance |
| `changes.patch` and the captures | At step 5, if `git apply -R --check` passes on the patch. If it fails, you may have been [giving the round up](#a-round-you-give-up): see below. Otherwise the tree moved on: step 3 |
| Captures without `changes.patch`, and your files hold the version before and nothing more | Past giving the round up: see below. Never build it again |
| Captures alone, or nothing | In step 3. With your files already edited, do not apply the direction's patch again |

**A round you had given up**, or were giving up, shows in the tree. The version before is round 1 for round 2. For a `change-<n>` it is `landed` of the surface in `tomlctl plan next --slug <slug> --get surfaces` once the round's patch is gone, and while it is there the version found from `stands`: run `open` again, which reads only the pictures.

- To see whether your files hold that version and nothing more, save them as in step 4 to a file in the session scratchpad, never into a round's folder, and compare it with the version's `changes.patch`. They differ in nothing but another row's work.
- **The patch is gone and they hold it**: the round is given up. Go on in step 7 at [Before you finish](#before-you-finish).
- **The patch is there and they hold it**: remove the patch, and go on at the same place.
- **The patch is there and `git diff` shows neither version in your files**: you were between the two. Run the third and fourth of the four commands, then remove the patch.

When round 1 has said `bolder` or `fix` and round 2's folder is not there, you are making round 2: `git diff` beside round 1's `changes.patch` shows how far you got.

## When something outside your task is broken

- **The capture command fails** for a reason in your own files: fix it. For any other reason, repair nothing. Another worker's edit may be half done, so try once more when you have nothing else left to do. If it still fails, name the failure in your note, say that no critic ran, and return the status your other checks earned.
- **The check reports a fault you do not hold**, such as a fixture that differs from the real data: note it and go on. A capture that is not whole is refused by `open`, and is then a failed capture, as above.
- **`open` or `read` is refused** for any other reason: put its message in the note, and go on as when no critic ran.
