# Direction

## Overarching

**The direction.** One version of each function, rule and message, the better one wherever it started.
The work prevents a copy where it can, by showing a worker what exists and letting it have and improve
the original; it catches the rest once per milestone; and it keeps a stored row for every copy a check
or a survey names, so that the counts, the times and the trigger of the larger cleanup are read and
never estimated.

**What it optimises for**, in this order when two of them pull apart:

1. The milestone's own work is never slowed by cleanup nobody asked for.
2. A copy that is never written beats one found later.
3. Nothing working is made worse: no existing user of a helper loses anything, and what they see
   changed is reported.
4. The harness gains as few parts as will do. This work must not itself add a second copy of a rule,
   a parser or a scan.

**What it gives up.** Some copies stay on purpose: those in tests and prose that agree, and those that
pass none of the tests for a fix. A copy found on a milestone of review fixes waits for the cleanup
round when no fix round is due there, unless those fixes wrote it and it already behaves differently.
The larger cleanup's fixes run after a milestone and not beside it, so each one costs up to four small
tasks and a gate before the next milestone starts.

**Expectations every task holds to.**

- **Improve, then use.** A task that needs a little more than something existing gives improves that
  thing and moves its users over. This holds for this plan's own tasks: the task files name the
  original to extend, and a task that finds a better one says so in its note.
- **Generalise for present callers only.** No parameter, variant or option without a caller in the
  same change.
- **One owner per rule.** The rules on copies live in the implement engine's `shared-code.md`. Every
  other text keeps only its own step and points there. The one exception is a text whose reader never
  opens a second file, such as a review lens, which keeps a one-line form.
- **One reader per fact.** Why a row was minted is read through one module. So is a block in an agent's
  note, and so is the use word of a `precedent` entry.
- **The store says it once.** A new key is added only for a fact no stored key already gives. An older
  plan, note or store without the new keys still loads and reads as it did.
- **Cleanup gives way.** The larger cleanup never shares a milestone with other work,
  except at the end of the flow, where it is one milestone with the cleanup round before the close. A task of it that
  fails is taken out with its edits saved, never replanned, so nothing waits for it.
- **Words for the user.** What a command or report prints about copies says found, fixed, deferred,
  dropped and left, and names the files, never a class id alone.

## Milestone A

The tool learns the facts the rules will rest on. Little that a user or a worker does changes yet:
what a view or a command prints, and what a scheduled fix may improve. The merges come first: one
reader of why a row was added, one finder of a block in an agent's note, one page for the check
classes. They change behaviour in two places only: which rows call for a duplicate check, and that a
sources block quoted inside another fence is no longer read.

- Each new part replaces what it would otherwise sit beside. A task that adds a reader moves the old
  readers onto it in the same change.
- Reference text says what a verb does and stops there. When and why an engine calls it is milestone
  B's.
- An older store, note or plan without the new keys reads exactly as before, and says "not recorded"
  where a figure is asked of it, never 0.

### Shapes

**A run note** gains two optional lists. A note without them reads as it did.

```toml
[[provides]]
symbol = "dates::parse_iso"        # what later work can call, or the heading of a rule
path = "src/dates.rs"
use = "parse an ISO date, with or without a time"
changed = "a bad month now names the column"   # what an existing user of it sees differently, "" for nothing

[[reuse]]
need = "parse an ISO date"
found = "src/dates.rs parse_iso"   # "" when the search found nothing
did = "extended"                   # called | extended | followed | copied | new
why = ""                           # with copied: why the original could not be used
```

**A duplicate check's note** holds one fenced block, info string `toml duplicates`, after its sources
block. No duplicate is an empty block.

```toml
[[duplicate]]
what = "parsing an ISO date"
copies = ["src/forms/date_field.rs:40", "src/import/rows.rs:112"]
home = "src/dates.rs"              # the one place it should live, "" when none fits
class = "differs"                  # differs | rule-twice | passed-over | other
shipped = true                     # false when every copy is in tests, docs or prose
older = true                       # one of the copies was there before this change
```

`differs`: the copies already behave differently. `rule-twice`: a rule or a query is written twice in
shipped code. `passed-over`: shipped code repeats a helper it could have called. `other`: none of these.

**What became of each** is given to `plan run duplicates` as one record per duplicate, `n` being its
place in the note from 1:

```toml
[[record]]
n = 1
outcome = "fixed"                  # fixed | deferred | dropped | left
tasks = [12]                       # with fixed
item = ""                          # with deferred: the backlog item
why = ""                           # with dropped, and with left
```

**Stored**, as `[[look]]` stores a look and its surfaces: one `[[duplicates]]` row per check or survey,
with `milestone`, `source` (`check` or `survey`), `folder` (a survey's), `note` and `at`, and its
`[[duplicates.found]]` rows holding the keys above.

**A `precedent` entry** opens with its use: `call <path>[::<symbol>]`, `extend <path>[::<symbol>]`,
`follow <path>[::<symbol>]`, each with any words after it, or `none found: <search>`. `call` uses the
code as it stands. `extend` changes it and uses it, so the task holds its file. `follow` copies only
its shape. An entry that opens with none of these is the old form and means extends or follows.

## Milestone B

The rules take force. Everything here is text an agent acts on, and the worker pool's script.

- The rules on copies are written once, in the implement engine's `shared-code.md`. Every other file
  keeps its own step and a link.
- Take words away where a rule moves. A page that gains a step should lose the sentences that step
  replaces, and no page ends longer than its job needs.
- An agent reads these pages in the middle of work. Say what to do, when, and what the result looks
  like, in the order it happens.
- Every verb and flag named here is one the binary installed at the end of milestone A has.

## Milestone C

This repository's own copies in `tomlctl` and `glimpse`, found by the copies-only review U4 and picked by
the user. The picks in the harness text are milestone D. It is also the first real use of that review and
of the rules of milestone B, so what they get wrong is recorded and corrected here.

- The rows come from `tomlctl review schedule <ids> --slug reuse-before-copy --flow reuse-before-copy
  --milestone C`, not from `/apply`, which would add a milestone of its own.
- **Order of work.** The first rows put each shared helper in its home with a first caller. The next move
  the other callers, folder by folder, and then come the faults that sit in few files. One finding can
  therefore be finished by several rows: the row it is linked to builds the helper, and a row that lists
  the finding under "Also move" takes the callers in its own files.
- **A row does only its own files.** A caller of the same helper in another file belongs to another row,
  even when the finding's fix names it. Leave it as it is and do not request it.
- Moving a caller changes nothing it does, beyond what the finding or a decision names. When a caller
  needs something the helper lacks, improve the helper for all its users and name in the run note what
  they will see changed. Add no option that no present caller uses.
- A helper is taken from its home by its real name. Where a decision names another home than the finding's
  fix does, the decision holds.
- A copy in a test or in prose that agrees with its original stays.
- The survey, the elaboration and the run of this milestone happen in a session started after
  milestone B's commit. Command, skill and agent bodies and the worker pool's script load when a
  session starts, so an older session would survey and build by the old rules.

## Milestone D

The picks of review U4 in the skills, agents, commands and Workflow scripts: guidance that tells a reader
two different things, and scripts that check the same argument differently. Beside them stand a rule for
where an accept check belongs and four small faults left over from milestone C and its follow-ups.

- Its rows are the ids in U4's stored picks that C did not schedule. One row holds one group of pages, so
  that a page and the page it contradicts are read together.
- **One home for each rule.** A finding names the page that owns the rule. State it there once, and have
  the other pages link to it or keep only their own step. Where the finding names no owner, the page whose
  subject it is owns it.
- **The code decides.** Where two pages disagree on what a command does, read the code or run the command
  before writing, then correct the page that is wrong. A command is never changed to fit a page.
- **A finding's wording is a proposal.** Its meaning holds; write it as the page is written, and shorter
  where that says the same. Add no history, finding id or date to a page.
- **A row does only its own files.** A site the finding names in another row's file belongs to that row.
  Two findings are finished by two rows each: the row a finding is linked to, and one that lists it under
  "Also here".
- **What a script accepts changes only where a finding says so.** Every other argument, prompt and index
  key of a Workflow script stays as it is. The shared blocks first, then what sits in one script.
- The hand-back of a dropped milestone's backlog items, which this milestone was also to bring to the
  engine pages, landed with the fixes after milestone C. Nothing is left to do for it.
- An edit to a skill, agent or command body, or to a Workflow script, reaches only sessions started after
  it, so the run of this milestone works by the old text throughout.
