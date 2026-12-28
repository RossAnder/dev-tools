# Shared code: one version, the better one

The rules on copies: which version of a function, query, component, rule or message is kept, what may be changed to keep it, and which copies are worth a fix. Workers, the orchestrator, planners and reviewers all go by this page. When to look for a copy, whom to ask and what to record are each reader's own steps, in its own text.

Below, a **user** of a helper is whatever calls it or reads its words, and **the user** is the person the work is for.

## One version is kept

When something existing nearly does what is needed, improve it, move its users to it and leave one version. Never write a better one beside it.

Keep whichever of the two is better, wherever it started. The older one has no claim for being there first, and the newer one none for being new. When the newer one is better, the older one's users move to it and the older one goes.

Improving covers:

- making it visible to the code that needs it;
- handling more cases;
- moving it to a shared module;
- rewriting its words.

## What may change without asking

Change a helper or a message in ways its present users will see, as long as none of them loses anything. A clearer error, a case that used to fail and now works, and one wording in place of two are all such changes. Name each one in the run note, in `changed` on the helper's `[[provides]]` entry: what a present user of it sees differently.

Ask the user first when either holds:

- **A present user would lose something**: an input it relies on is now refused, a fact it shows is gone, or a result it depends on comes out different and no better.
- **The change is hard to undo**: a stored format, a published interface, or output that something outside the repository reads.

To know who would lose, read every present user of the helper before changing it, not only its definition.

## No option without a present caller

Add no parameter, variant or setting that nothing in the same change uses. A caller that a later task may bring is not a present one.

Two things that would need a switch to share one body stay two. A flag that picks between two behaviours keeps both versions and hides them in one function. Share the part that is the same, when it stands on its own, and leave the rest apart.

## How far to fold in old copies

Improving a helper often shows other old copies of it. For each:

| Where the copy is | What happens to it |
|---|---|
| In a file the task holds or is granted | Its users move to the kept version and the copy is deleted, in the same change |
| In a file held by another unfinished task of the same milestone that could run beside this one, neither waiting on the other | It is named in the note, with its file and line, and left alone, since a request for it is always denied |
| In any other file | The file is asked for. When it is not granted, the copy is named in the note, with its file and line |

A copy left alone is not a reason to hold back the improvement.

## Which copies are worth a fix

Three kinds of copy can cause trouble, and each is worth a fix before the milestone's gate. The class is the name it has in the block of a duplicate check's note ([plan-duplicates.md](../../tomlctl/references/plan-duplicates.md#the-block)).

| Class | The copy | The trouble |
|---|---|---|
| `differs` | The copies already differ, in what they do or in what a user reads | One of them is wrong, or two people are told different things |
| `rule-twice` | A rule or a query is written twice in shipped code | The next change to the rule reaches one of them |
| `passed-over` | Shipped code passes over a helper it could have called | A fix to the helper never reaches this code |
| `other` | None of these | None yet |

Take the first class that fits, reading down the table. A helper that needed a small improvement first still counts as one that could have been called.

An `other` copy goes to the cleanup round when it is worth having once, and is dropped when it is not. It is worth it when one version would be shorter and as easy to read, with a home its users can already reach.

Copies in tests and in prose that agree with each other stay. A test that spells out its own setup, and a page that repeats a line its reader needs there, are doing their job. Prose that disagrees is `differs`.

## Choosing the home

1. The recorded owner of the concern, when there is one. `tomlctl owners list --touching <path>` gives the entries for a file at hand, and `tomlctl owners list --template '{concern}: {owner} {symbol} (stale: {stale})'` the whole record in short form.
2. Otherwise, where the copies' common caller or the data they work on lives.

Never choose a module that a later milestone of the plan removes or replaces, whichever of the two named it. Take the next best place, one that will still be there.

The home settles where the kept version lives, not which version is kept: a better copy found elsewhere moves into the home.

## What is not a copy

Code that looks alike and would change for different reasons is not a copy, however close the text. Ask what would make someone edit each one. When the same request would change both, they are one thing written twice. When a request would change one and leave the other right as it stands, they are two things, and joining them makes the next change harder.

The reverse holds too: two pieces that share no line but answer the same question, such as which records count as open, are copies.
