# What a grade changes

A grade says how settled a design is, and so what an agent may do under it. It is no mark for how good the design looks. The project has one grade, and an area may have its own, which replaces the project's for the surfaces in it. `tomlctl design show --path <path>` prints the one that holds for a file. An area named by `passages` alone matches no path, so for a surface held to one of its passages and in no area by its files, that area's grade holds: read it under `declaration`.

**Only the user changes a grade.**

## The three grades

| | placeholder | forming | settled |
|---|---|---|---|
| In short | something plain to build on until there is a design | the design is being found | the design is known |
| Directions vary in | layout | layout, and the look of what is still open | arrangement only |
| Looks come from | simple tokens and shared parts | the document where it has decided, tokens and shared parts everywhere; what is still open is explored | the document |
| The critic asks | is it clear, does it do its job, and would another arrangement or part do the job better. Looks count in the overall choice at every grade; plain looks never make a page dull | the same, and does it have the character the document describes | the same as under forming |
| Rules that block | only the passages in `firm` | those in `firm`, and every rule outside an area of a lower grade | the same as under forming |
| A new pattern | needs a reason, and is kept cheap to restyle | is proposed for the document | may be built, is named as new at the finished look, and is written into the document when the user accepts it |

"Still open" is what the document lists under Open questions, or says elsewhere that it has not decided.

The last two grades block by the same test, and differ in how much there is to break: a forming document has decided less, and more of it tends to lie in areas of a lower grade.

A measured break and a must-have the user confirmed block at every grade. The table is only about the document's rules. A rule that does not block is still advice: follow it, or say why not.

## Dull, at each grade

A surface can be called dull at every grade, but not for the same thing.

- **Placeholder**: dull means that another arrangement or another part would do the job better. Plain looks are what the user asked for, and are never the reason.
- **Forming and settled**: it can also mean that the surface has none of the character the document describes.

The answer to dull under a settled design is a bolder arrangement in the same language, not a new look.

## What becomes of a new pattern

A pattern is new when the document has no part or rule for it. At no grade is being new a fault. Building a second part for a job that already has one is, and so is forcing a part into a job it was not made for.

- **Placeholder**: say what job it does that no shared part does. Take all of its looks from tokens, so that restyling it later is a change in one place.
- **Forming**: the same, and propose it for the document: its row for "Choosing a part", and any rule it brings. It is an offer, and the user decides.
- **Settled**: build it in the design's own language. Name it as new at the finished look. When the user accepts it, it goes into the document in the same commit as the surface.

## A placeholder document

A page or two. Its purpose is to let screens be built now and take a real design later, so it should be:

- **light, clear and functional**: it reads easily and draws no attention to itself;
- **simple in its tokens**: a few text sizes, one spacing scale, a small set of colours named for what they are for;
- **free in layout**: an attitude, not a grid, because layout is what is being tried out;
- **sparing with firm rules**: only what the user wants kept whatever the design becomes.

Tokens, "Choosing a part" and Layout are enough to begin with. Character, References and the rest can wait for the session that looks for the real design. [document.md](document.md) says what each part holds.

One thing is not free: every look goes through a token or a shared part. That is what lets a finished screen move to the new design when the tokens and parts change, without being opened again. `tomlctl design looks` lists the literal colours, sizes and radii that would stay behind.

## Signs that a grade is out of date

These are something to tell the user, never to act on. Say it in a sentence, with what you saw, when you are reporting to them anyway. It is no reason to stop them, and until they answer the grade holds as written.

| Grade | Signs that it no longer fits |
|---|---|
| placeholder | the user's remarks at finished looks are about character and no longer about layout; the document has grown a Character, or most of its rules have become firm |
| forming | Open questions is empty, or nothing on it has come up for several surfaces; the user keeps choosing the same look |
| settled | the user keeps accepting new patterns, or departures from the same rule; they call screens dull that keep every rule; they ask for a look the document forbids |
| any | one part of the project keeps getting different answers from the rest, which may be an area of its own; the tokens or shared parts have changed a good deal since `graded_on` |
