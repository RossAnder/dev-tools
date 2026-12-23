# What a design document holds

A project keeps its design in one Markdown document, on any stack: web, QML or terminal. Planners, builders and critics all read it, mostly a passage at a time, so each part below has to make sense on its own. `.claude/design.toml` says where the document is and how settled it is. [grades.md](grades.md) says what that grade changes, and how much a placeholder document needs.

## Contents

- [The parts](#the-parts)
- [Character](#character)
- [Tokens](#tokens)
- [Choosing a part](#choosing-a-part)
- [Rules](#rules)
- [Layout](#layout)
- [Open questions](#open-questions)
- [References](#references)
- [Liked and disliked](#liked-and-disliked)
- [A project that already has a document](#a-project-that-already-has-a-document)
- [`.claude/design.toml`](#claudedesigntoml)

## The parts

| Part | Holds | Read most by |
|---|---|---|
| Character | what the design is like, and what it never does | the planner drawing directions, the builder, the critic |
| Tokens | where the values live and what each name is for | the builder |
| Choosing a part | which shared part does which job | the planner, the builder, the critic |
| Rules | what a surface must keep to | the builder, and the critic, who quotes them |
| Layout | how a surface is arranged | the planner, the builder |
| Open questions | what is not decided yet | the planner, and the next design session |
| References | what was taken from elsewhere, and what was left | the next design session |
| Liked and disliked | the user's words on the project's own screens | the critic |

Three headings are looked up by name, so write them exactly so: "Character" and "Liked and disliked", which are given with every surface, and "Choosing a part", whose table is read by `tomlctl`. Each belongs in the main document, once.

## Character

A few sentences on how the design feels and what it puts first, and then what it never does. Test it by putting another app's name in: if the sentences still fit, they say nothing yet.

- Says nothing: "Clean, modern and easy to use, with a focus on clarity."
- Says something, for an app of tide times: "A notice board on a harbour wall. One number is what you came for, and it is large enough to read at arm's length. The rest of the day stands under it in the order it will happen. It never asks you to choose before it tells you something, and it never decorates the sea."

What it never does is worth as much as what it is. It is what stops a bolder version from becoming some other app.

## Tokens

Where the tokens are defined, by path, and what each name is for:

| Token | For | Not for |
|---|---|---|
| `surface-raised` | a panel above the page | marking a selected row |
| `text-muted` | what the reader may skip | an error or a warning |

Never copy a value into the document. The token source holds it, and a second copy goes stale without anyone noticing. A token source is whatever the stack has: CSS custom properties, a QML singleton, the style constants of a terminal program.

When a surface needs a value no token gives, the answer is a new token or a different one, never a literal in the screen.

## Choosing a part

One row per job a user does, not one per part, so that a reader who knows the job finds the part:

```markdown
## Choosing a part

| Job | Part | Not for | Use instead |
|---|---|---|---|
| compare many things by the same few facts | `DataTable` | things known by their picture | `CardGrid` |
| choose one of a few, all in view | `SegmentedControl` | more than five choices | `Select` |
| see that something happened, and carry on | `Toast` | anything the user must act on | `InlineNotice` |

**`Toast` or `InlineNotice`.** A toast leaves by itself, so it may only say what the user can afford to miss. If
missing it would cost them something, it is a notice, beside the thing it is about.

Internal: `Backdrop`, `FocusTrap`
```

- **Job** is what the reader of the screen is doing, in plain words. "Shows a list" is no job.
- **Not for** is the misuse people actually reach for.
- **Use instead** names the part for that misuse, or says in words what to do.
- After the table comes one short paragraph for each pair people confuse, saying what decides between them.

`tomlctl` reads the table in one form, and [The table of parts](../../tomlctl/references/design.md#the-table-of-parts) says how a part is written and what `Internal:` is.

Say nothing here of a part's looks or its properties: its source has them. When no row fits a job, a new part may be right, and [grades.md](grades.md#what-becomes-of-a-new-pattern) says what becomes of it.

## Rules

Each rule is one sentence that can be quoted and can be broken. A critic blocks a surface on a rule only by quoting it, and only where the grade lets it. A reason may follow in a sentence of its own.

```markdown
## Rules

1. Nothing scrolls sideways. A table that does not fit drops columns.
2. A panel holds one primary button at most.
3. Colour marks a state and is never decoration.
```

- No rule: "Keep screens uncluttered." Nobody can show that it was broken.
- No rule: "Buttons are 34 px high." That is a value, and belongs in a token.

Number the rules, or open each with a bold phrase. `tomlctl` can then name one alone, which a rule in a bulleted list does not allow.

Write few. Every rule costs later surfaces some freedom, so it should stop something that did go wrong, or that the user has said they do not want. Accessibility is a rule here only if the project chooses to write it as one, such as "Every control can be reached by keyboard". The harness adds none of its own.

## Layout

How a surface is arranged: what it is built around, how dense it is, what happens when the window is narrow or wide, and where navigation and actions go. Write an attitude with its reason rather than a template, since a template gives every screen the same shape: "The thing the user came for takes the most room, and controls stand beside what they change."

What must hold everywhere goes under Rules instead.

## Open questions

What is undecided, one line each, with what depends on it: "How charts look: they borrow the table's colours until this is settled." It tells a planner where directions may explore, and the next session where to begin. A question that has been answered moves into the part it belongs to and leaves this list.

## References

One entry for each image, link or app the design learned from:

- **What it is**: the link, or a description when there is none.
- **Date**: when it was looked at.
- **Taken**: what the design uses from it, in terms of type, density, colour, shape or motion.
- **Left**: what does not carry over, and why.

Write down what was learned, since the page behind a link changes. Keep other people's images out of the repository.

## Liked and disliked

Screens of this project that the user called good or dull, each with the date and their words, unpolished:

- Good, 2026-03-04, the day view: "I can read it from across the room."
- Dull, 2026-03-04, the settings page: "correct, but it could be any app."

They show a critic what this user means by good and by dull. They are examples, not rules: one that should bind every surface is also written as a sentence under Rules.

## A project that already has a document

It keeps its text and its order, and gains only what it lacks.

- A part it has under another name stays under that name. Name that passage in `core` rather than writing it a second time.
- "Choosing a part" is nearly always missing. Add it at the end, under exactly that heading.
- Rules spread through its text stay where they are: a sentence can be quoted from anywhere in the document.
- Where the text no longer matches the code, tell the user and correct that sentence, not the passage around it.
- Passages that served one finished piece of work stay too. Leave them out of `core`.

## `.claude/design.toml`

Written by hand, with the user, in a design session. [design.md](../../tomlctl/references/design.md#the-file) in the `tomlctl` skill has an example and says which values are refused. What to put in each key:

| Key | Write |
|---|---|
| `document` | the path of the one main document |
| `grade` | `placeholder`, `forming` or `settled`, as the user graded it |
| `graded_on` | the date they did |
| `reason` | why, in their words and not a summary of them |
| `tokens` | the files where the values are defined |
| `parts` | the files of the shared parts, as globs that leave tests and helpers out |
| `core` | the passages every surface needs: as a rule Rules, Layout, Tokens and "Choosing a part", and whatever stands in for Character in an older document |
| `firm` | the passages that block at every grade, a placeholder included: only what the user said must always hold |
| `also` | companion documents, when a passage of one is named in `core`, `firm` or an area |

Keep `core` short. It is given with every surface, whatever that surface is, and everything else can be asked for by name.

An `[[area]]` is a part of the project that is more or less settled than the rest. It has its own `name`, `grade` and `reason`, and one or both of:

- `paths`, when the area is a place in the code, such as the charts;
- `passages`, when it is a topic, such as motion. These are given with every surface in the area.

Its grade replaces the project's for the surfaces in it. Add one only where the user said that part differs.

A passage is named by its opening words. `tomlctl design passages --outline` lists the names, and `tomlctl design check` reports a name that opens nothing, a path that is not there, and a shared part the table does not mention.
