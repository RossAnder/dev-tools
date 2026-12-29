# Direction

## Overarching

**Surface first.** The unit that is planned, built, judged and shown to the user is a surface: a screen, panel or
window with one job. A capture state is only a picture of it. Questions such as "is it dull", "is this the right
part" and "is it worse than before" have an answer only for a whole surface, so one record holds the surface, one
builder owns it, and one critic sees all of it.

What this optimises for: surfaces with character that do their job, few stops for the user, and a builder that keeps
what it learnt between revisions. What it gives up: the smallest change to the harness, and strict sameness between
what was picked and what lands.

Every task stays consistent with these expectations:

- **Judge the surface, never a picture of the pick.** The picked direction is a starting point. No agent compares a
  build with it, and a departure is reported, not failed.
- **Three things block, and nothing else**: a measured break a person would notice, a quoted rule of the design
  document, and a must-have not kept. Dull, a wrong part and a misalignment are said, and never block.
- **The document outranks taste.** Order of authority for builders and critics: the project's design document, then
  the surface's must-haves, then general taste.
- **Grades set the work.** Placeholder: experiment with layout, take every look from tokens and shared parts, judge
  clarity, job and shape. Forming: the same, plus the look of areas still open. Settled: vary arrangement only, and
  the document's rules hold. An area's own grade replaces the project's for the surfaces it names.
- **Compare, never score.** The critic says which of two is better, blind to which is new, with the order swapped on
  a second reading. An answer that changes with the order means no clear difference.
- **One bold move, then the user picks.** A dull surface gets one bolder version, built around one named change of
  arrangement, emphasis or part. Where a blocker stands in only one of the two, the other lands. Where none does, the
  user sees both at the finished look, and the critic's preference is told and decides nothing.
- **Speak in tokens and parts.** A remark or a fix names the token or the shared part. A pixel distance is never an
  instruction.
- **Two looks.** The user is stopped at the directions, with the must-haves in the same sitting, and at the finished
  surface. Everything else is settled without them and reported.
- **Scripts measure, critics judge.** Overlap, cut content, size, errors and unchanged captures are decided by a
  command with an exit code, never by an agent's eye or an orchestrator's checklist.
- **Verdicts travel in notes.** A critic called by a builder writes its note, and the builder reads that file. The
  spoken reply of a critic called from inside a Workflow is lost, as a live test on 2026-12-23 showed.
- **Every stack through one contract.** Web, QML and terminal surfaces share the records, the critic and the capture
  contract. Only the measuring differs.
- **The old path keeps working until nothing uses it.** Milestones planned with planted controls finish on the path
  they were planned for. New files stand beside the old ones, which go in a last step.

## Milestone A

The measuring. A script that is wrong costs trust in everything after it, so this milestone first removes the false
alarms (sticky bars, long values in inputs, clamped text) and then adds what is missed (inline icons, painted boxes).
It lands alone, because projects that capture today gain from it at once.

Read every task here against three questions. Would a person notice what this reports? Then it may block. Is it a
fault of the capture and not of the screen? Then it is reported as that, and never sent to a builder as a defect. Is
it only evidence, such as a misalignment? Then it goes in `capture.json` and stops nothing. `geometry.json` keeps its
four kinds and its shape, since `/review` reports every entry in it as a defect.

The web probe, the QML walker and the terminal check stay three pieces of code that report in one shape. A project
supplies what only it knows: window sizes, whether a state should fit, and a mark on deliberate
overlays.

## Milestone B

The records. Each one exists because a later step has to read it without a person or a model interpreting prose: the
builder reads must-haves and parts, the critic's arguments come from the surface, `plan next` finds the finished look.

Nothing here judges a design. `tomlctl` checks that a blocker is one of the three kinds and that a quoted rule stands
in the document; what is dull or wrong is the critic's word, stored and shown. Every new key is optional and written
only when set, and a milestone planned with capture states and controls loads, saves and runs as before.

## Milestone C

The design session. It is a conversation, not a form: the skill reads the code first so that it asks nothing the code
answers, takes references one at a time and asks what to take from each, and shows choices as specimens rather than
describing them. It ends with a document an agent can quote and a grade in the user's own words.

A placeholder document is short on purpose: tokens, shared parts, a layout attitude and few firm rules. A settled one
says what the design is, what it never does, and which part serves which use. A project's existing document is kept as
it stands and gains only what is missing. Only the user moves a grade.

## Milestone D

The path itself, and the critic it rests on. Read every task here by the user's own test of failure: too many stops,
pages that are correct but dull, the wrong parts, and attention on pixels over tokens and feel. An instruction that
adds a stop, a measurement for a judge to make, or a rule that makes a builder safer and duller is wrong here even
when it reads well.

New reference files, agents and Workflows stand beside the old ones and carry names of their own. A milestone holds
either surfaces or capture states with controls, and that alone decides which path runs.

## Milestone G

What the test pairs showed: the critic's preference is not the user's, on about half the pairs, whatever its rules say.
So its preference may decide which version stands in the tree while the gate runs, and may not decide what the user
sees. Where a builder made two versions and nothing blocks either, both are shown. A blocker still decides alone.

Read every task here by the same test as milestone D. The user is still stopped once, the second version adds a picture
and not a question of its own, and the page says in one line which one the critic prefers and why. It runs before
milestone E, so that the web proof is made on it.

## Milestone E

Deferred. What the first real web milestone says about the path, turned into corrections before a second project
depends on it.

## Milestone F

Deferred. The corrections from the QML surface, and the removal of the old path once no unfinished flow runs it.
