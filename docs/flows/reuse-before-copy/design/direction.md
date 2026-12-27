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

This repository's own copies, found by the copies-only review and picked by the user. It is also the
first real use of that review and of the rules of milestone B, so what they get wrong is recorded and
corrected here.

- The survey runs with `--flow reuse-before-copy`, and this milestone's elaboration schedules the picks
  with `tomlctl review schedule <ids> --slug reuse-before-copy --flow reuse-before-copy --milestone C`,
  not through `/apply`, which would add a milestone of its own.
- Known candidates to hand the survey: the milestone lookup written again in `emit.rs`, `probes.rs`,
  `check.rs`, `target.rs`, `ready.rs`, `closure.rs`, `add.rs` and `run_look.rs`, and its refusal worded
  a second time in `milestone.rs`; and the `implement:` step prefix written in ten files under
  `tomlctl/src/plan/`.
- A copy in a test or in prose that agrees with its original stays.
- The harness text is surveyed with `doc-consolidation` cells beside the `duplication` ones, since
  `duplication` leaves guidance written twice to that lens.
- The survey, the elaboration and the run of this milestone happen in a session started after
  milestone B's commit. Command, skill and agent bodies and the worker pool's script load when a
  session starts, so an older session would survey and build by the old rules.
