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

The builder's last build stands in `<surface-dir>/round-<r>/`. To find `<r>`, take the newest round whose folder holds `critique.json`, in the order `after-<n>`, `change-<n>`, `after-<n-1>` and so on down to `2` and `1`; its `keep` names the round. `<n>` is how many of the milestone's looks so far asked for a change of any surface, 0 at the first.

```bash
tomlctl capture check --dir <surface-dir>/final --state <state> --must-fit <state> --against <surface-dir>/round-<r>
```

Name every state by `--state`, or by `--must-fit` when the surface marks it `must_fit`. Leave `--against` out when no round was ever read.

| The report holds | It is |
|---|---|
| an entry under `breaks` | A blocker, whether or not a critic saw it |
| a `covered` or `did-not-fit` fault | Something wrong on the screen. It blocks when the critique lists it, and is told either way |
| any other fault | A fault of the capture alone. Tell it, and mint no fix row for it |
| a state missing from `unchanged` | A screen the critic has not read: step 3 |

**When a surface has no capture at all**, there is nothing to show, and `plan page` refuses. Ask nothing, mint nothing, leave the milestone uncommitted, and report what the capture command said. The next invocation comes back to this step.

**When the user has already landed exactly this.** A gate that had to run again after a landing brings you here once more. If the newest look is `land` and `unchanged` names every state of every surface that landed, the answer still holds: record the same look again, with the same `blockers` and `backlog` and a `why` that says so and repeats their words, and go on to the commit without asking.

### 3. The critic, only where the screen changed

For a surface whose every state is `unchanged`, open nothing: its critique stands. For one whose capture changed, open the one round there is for it:

```bash
tomlctl plan critique open --slug <slug> --milestone <id> --surface <surface> --round after-<n>
```

Invoke the `ui-critique` skill once per reading and read the round, exactly as [surface-loop.md](surface-loop.md), step 5, has the builder do it, its second chance, `--partial` and a critic that cannot be started included. Whatever `next` says, build nothing: this round tells the user, and starts no further one.

- **"is read already"** means that nothing changed since an earlier session read it. Take its `critique.json`.
- **"no round before it is read"** means that the builder had no critic. The surface goes to the look with none.
- **Any other refusal**, such as a capture that is not whole: go on with the critique there is, and say which states it never saw.

### 4. Write and open the page

```bash
tomlctl plan page --slug <slug> --milestone <id> --kind finished
```

One page holds all the surfaces of the milestone: each finished screen beside the old one, the critic's word, what blocks, the builder's departures and the new patterns. Open the printed `path` in the user's browser from disk, and give its full path in the chat. Never publish it or upload anything from it.

### 5. Say what is weak

The user should know the worst before they open the page. Write this in the chat, ahead of the question, surface by surface, in plain words and in this order. Leave out a line that has nothing to say, except the critic's word, which every surface gets.

| Say | From |
|---|---|
| **What blocks**: the state, the rule, must-have or break, and what it looks like | `blockers` of the critique, and the check's `breaks` that are not among them |
| **The critic's word**, in a sentence of its own. "The critic calls it dull" is said in those words, with the bolder move it named. Not dull is said too, with what is particular to the surface | `dull`, `bolder`, `particular` |
| **Whether any state is worse than before**, each by name with the reason. That none is, or that nothing was compared, is said too | `worse_states`. After round 1, a state whose own `against` is `worse` is worse than the build before it, which is told as that |
| **Each part called `forced`, `needless-new` or `wrong-job`**: the part, the one the critic would put there, and the builder's answer, or that it gave none | `parts`, and the deviation that names the part |
| **What the builder changed from the direction** | The other `deviations` of its attempt |
| **Each new pattern by name**, with its job, and that landing the surface writes it into the design document | `new_patterns` of its attempt |
| **What was not judged**: a round read with `--partial`, no critic at all, a state the critic never saw, a fault of the capture | `unread`, and steps 2 and 3 |

The critique is the newest `critique.json` of step 2 or 3. When that round is an `after-<n>` with `unchanged` states, it holds the parts of the changed states alone: read `parts` in the critique of the round `previous` names as well. The builder's attempts are read by one call; the newest of each row that builds the surface counts:

```bash
tomlctl items list .claude/flows/<slug>/plan.toml --array attempt --where milestone=<id> --select task,deviations,new_patterns --lines
```

End with what you would do and why. When the critic calls a surface dull or a state worse, say which change you would ask for: a page that is correct and dull is not finished because nothing blocks it.

### 6. Ask once

One question through the picker covers the whole milestone, by the `dialogue` skill. Its text ends "or pick Other and say what to change", and says that a surface they do not mention lands.

| Option | When it is there | Its description says |
|---|---|---|
| **Land it** (Land them all) | Always | What it accepts: each standing blocker, which goes to the backlog, and each new pattern, which goes into the design document |
| **Keep the old screen** (Keep the old screens) | A surface of this look has `replaces` | Which surfaces go back, that the new ones land, and that the milestone is then committed with no second look |
| **Not now** | Always | The milestone stays uncommitted and is shown again next time |

Mark "(Recommended)" only on what you recommended in step 5. When that was a change, no option carries it.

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

- `answer` is `land` when every surface named lands, and otherwise `change`, also when one only keeps the old screen.
- `why` is the user's own words, whole, or the picked option's label. With several surfaces, say which words belong to which: a later session mints from this field.
- `word` is the critic's word in one line, left out when no critic read the surface. `blockers` lists what stands, `[]` for nothing.
- `departures` and `new_patterns` come from the builder's note by themselves. Give `new_patterns` only when the user refused one, with those they accepted.
- A surface that landed or went back at an earlier look is left out, unless its screen changed since and was shown again.

Record one look for each time the user answered, and never a second for the same answer.

## Act on the answer

| Answer | What follows |
|---|---|
| Every surface lands | [New patterns](#new-patterns-before-the-commit), then [finish.md](finish.md), step 8 |
| A surface is to change | One row for it, below. Launch, gate, and this look again |
| A surface keeps the old screen | One row for it, below. Launch and gate; then the commit when no surface was to change, and otherwise the look, for the changed ones |

Every row is minted with `tasks add-many`, in the shape and with the `needs` of [replan.md](replan.md), "New tasks". Its `reason` opens `look <id> round <n>: `, with `<n>` counted anew: the looks of the milestone in which any surface was answered `change`, the one just recorded included. That is 0 when this and every earlier look only landed or kept screens.

```bash
tomlctl items list .claude/flows/<slug>/plan.toml --array look --where milestone=<id> --select at,surfaces --lines
```

Then go to [run-milestone.md](run-milestone.md), step 3.

**Change: one row per surface**, however many things the user named for it.

- `spec.surface` names the surface. With the `reason`, that gives its builder the one round `change-<n>`, judged beside the `final/` the user saw.
- `spec.outcome` holds the user's words as they said them, and nothing you make of them: no pixel value, part or layout they did not name.
- `files` are those of the rows that built the surface, and any other file the change plainly needs, such as the tokens. `constraints`, `design`, `executor` and the checks still true of the surface are copied from the row that built it.
- When the words go against a must-have the surface records, bring the record in line first with `tomlctl plan surface set`, or the critic will block what the user asked for.

**Keep the old screen: one row per surface**, which takes the surface's change out again.

- It carries **no** `surface` key, so it runs no loop and opens no round.
- `files` are those of the rows that built the surface, the ones they created included. List who else holds each, by the holder query of "New tasks".
- `spec.outcome` sorts them by that. A file no other row of the milestone edits goes back as `HEAD` has it, and one that `HEAD` does not have is deleted. A file another row edits too loses only this surface's own hunks, and the outcome names that row and what of it has to stay. A fix row minted for the surface's own rows is no other row.
- `spec.means` says how: the worker reads the old text with `git show HEAD:<file>` and the surface's hunks in `<surface-dir>/round-<r>/changes.patch`, and edits by hand, since no worker may restore a file through git.
- `spec.accept` proves both kinds, each with `kind = "forward"` and `run_by = "worker"`. For the files that go back whole, `test -z "$(git status --porcelain -- <file> <file>)"`. For a shared one, a search that finds what the other row added and no longer finds the surface's own.

A token or a shared part another row made for the surface stays. Say so in the report when nothing uses it now.

## New patterns, before the commit

Once `plan next` prints `commit`, and before anything is staged, read the looks of the milestone. Take each surface whose newest answer is `land`, and write every name in its `new_patterns` that the design document does not hold yet. This also covers a surface that landed beside one that kept the old screen, where no further look brings you here.

For each, invoke the `design-language` skill in its mode for adding one accepted pattern. Name the pattern, its job, its part and where it is used, from the builder's note. It asks nothing. It gives back the paths it changed: add them to both path files of the milestone's work commit ([finish.md](finish.md), step 10), since no row owns them. With no design declared there is nowhere to write a pattern; the report names it instead.

## What is committed

The critic's notes, `docs/flows/<slug>/notes/run/ui-<id>-<surface>-<round>-<reading>.md`, are records of the run and go in the flow-store commit with the run notes. Captures, rounds and pages stay under `.implement-runs/`, which is never committed: copy none of them into `docs/`.
