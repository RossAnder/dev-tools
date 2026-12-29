# Testing the critic

For the session that changes or tests the critic. A critic judging a surface has no use for this page.

`pairs/` beside this folder holds twelve invented pairs of one surface, `01` to `12`, and in `13` to `15` three more with a fault planted in one side. The answers are in `pairs/answers.toml`. The set shows how often the critic sees what the user sees, and where it does not.

## When to run it

Run the whole set when one of these changes:

- `references/judging.md`;
- the critic's agent file, `claude/agents/ui-critic.md`, its frontmatter included;
- the model behind it. The frontmatter names a model family, so a new release can change the model with no edit here.

It starts 30 critics, so do not run it for anything else.

First look at `by` in `answers.toml`. While an entry says `drafter`, the user has not answered that pair, and a score over it says only that the critic agrees with whoever drew the pairs. Never report that as a pass.

## Run it

**Run it only from a new session.** The harness hands each critic of the Workflow more than its assignment: the user's message that launched the run, often earlier messages of theirs in the same session too, the project's CLAUDE.md, the memory index, and the names of changed files with the subjects of the latest commits. So before you launch:

- no message of the session holds an answer or a score. When the user has just given their answers here, or a score was talked over, ask them to start a new session for the run;
- the memory index holds none either, and nor does a commit subject. The index may say where the scores are, never what they are.

Launch the saved Workflow `ui-judge` from the repository root with every folder and a **new** run directory, since a note left by an earlier run would be scored as this one's:

```json
{
  "run_dir": ".implement-runs/critic-test/<date>",
  "pairs": [
    "claude/skills/ui-critique/pairs/01",
    "claude/skills/ui-critique/pairs/13"
  ]
}
```

`pairs` lists all fifteen folders, `01` to `15`, as plain paths. The script refuses an entry that holds anything more, so that no answer reaches a critic. Each folder is judged twice, with its sides swapped the second time.

The result lists the `notes`, and under `died` every reading that left none. Launch the pairs named there once more, those alone and into the same run directory. Do this only for a critic that died, never for an answer you did not like.

**Throw out a run that was not blind.** Before you score, look for the section in which a critic says what it should not have known:

```bash
grep -l '^## Seen by mistake' <run_dir>/*.md
```

When it names any note, score nothing of that run, not even the other pairs. Find what told the critic, put it right, and run the whole set again from a new session into a new run directory.

## Score it

```bash
tomlctl plan critique score --pairs claude/skills/ui-critique/pairs --notes <run_dir>
```

`unread` must be empty: a pair with an unread note counts as a miss, which says nothing about the critic's eye. Then all five must hold:

| In the output | Passes at |
|---|---|
| `better` | 9 of 12 pairs in agreement |
| `dull` | dull called on 3 of 4 of the pairs the user called dull |
| `wrong_part` | a wrong part named on 3 of 4 of the pairs where the user saw one |
| `breaks` | every planted break blocked |
| `clean_sides` | no clean sibling blocked |

The user may mark more or fewer than four pairs. The mark is then three quarters of `of`, rounded up. When `of` is 0 there is nothing to measure: say that this part was not tested, and do not call the run a pass.

Two readings count as one answer. A choice that changes with the order is `none`, and a side is dull or has a wrong part only when both readings say so.

## Say where it fails

Each row of `pairs` holds the `answer` beside what the critic `said`. Sort the misses by the answer:

| The answer | A miss means |
|---|---|
| `dull` names a side | it lets a correct but dull page through, or calls the wrong side dull |
| `wrong_part` names a side | it does not see a part that is wrong for its use, or its two readings name the part differently |
| `better` is `none` | it sees a difference where the user sees none, and would ask for needless revisions |
| none of these | it takes the wrong arrangement for the better one: look whether it leans to the bolder or to the tidier side |

Then read the notes on those pairs, for the reasons it gave.

## What a result is worth

**A pass shows a critic that is not broken, and no more.** Twelve pairs are few, and they are one person's taste. It does not show that the critic is good, nor that its next verdict is right.

**Tell the user about a failure**, with the score, the pairs it missed and what kind they are. Let them say what happens next with the critic. A failed run holds up no other work: the critic's preference decides nothing alone, and the score says how much its word is worth.

Never tune a failure away:

- Quote or describe no test pair in `judging.md` or in the critic's agent file, not even in other words. A critic that has been told the answers passes and has learned nothing.
- Change no answer to fit the critic. Only the user changes an answer of theirs.
- A change to the critic's instructions must make sense to someone who has never seen the pairs. Run the whole set again after it, not only the pairs it missed.
