# The records of the path

The shapes that pass between planning, building, judging and the finished look. Each is written by one verb and read
by the others through `tomlctl`.

## The design home

`.claude/design.toml`, written by hand in a design session and read by `tomlctl design`. It is a declared config like
`.claude/gates.toml`, not a store, so it has no sidecar.

```toml
document = "docs/DESIGN.md"
grade = "forming"
graded_on = 2026-12-23
reason = "the shell is settled, the charts are not"
tokens = ["web/src/tokens.css"]
parts = ["web/src/shared/**/*.svelte"]
core = ["Look", "Layout"]
firm = ["Nothing scrolls sideways"]
also = ["docs/design/charts.md"]

[[area]]
name = "charts"
grade = "placeholder"
paths = ["web/src/charts/**"]
reason = "not looked at yet"
```

- `document`, `grade`, `graded_on` and `reason` are required. `grade` is `placeholder`, `forming` or `settled`.
- `core`, `firm` and an area's `passages` name passages of the document or of a file in `also`.
- An area needs `paths` or `passages`. Its grade replaces the project's for the surfaces it names; where two areas
  match, the one whose matching glob is longer wins.
- **What blocks by grade**: under `placeholder`, only passages in `firm`; under `forming`, those and every rule outside
  an area of a lower grade; under `settled`, every rule of the document but those inside an area of a lower
  grade that are not in `firm`.

## Passages

A passage starts at a heading, at a numbered item, or at a line opening in bold, and runs to the next start of the
same or a higher rank. It is named by its opening words, and a name that opens more than one passage is refused with
the candidates listed, unless it is the whole heading, item or bold opening of exactly one of them, which is then meant. A passage over 12 KB prints cut, with the count of what was left out and the names of the
passages inside it.

## Choosing a part

The passage of the document headed "Choosing a part" is a table with the columns `Job`, `Part`, `Not for` and
`Use instead`, one row per job, and after it an optional line `Internal:` listing parts no screen should pick. A part
is written in backticks as its file's stem, such as `SegmentedControl` for `SegmentedControl.svelte`. `Use instead`
names a part, or says in words what to do. Every reader of the table goes through `tomlctl design`, which holds the one
parser.

## Surfaces

`[[milestones.surfaces]]` in `tasks.toml`, written by `tomlctl plan surface set`. Optional within schema version 8 and
written only when set. A milestone holds surfaces or `ui_states`, never both.

```toml
[[milestones.surfaces]]
id = "library"
job = "find one book among many and open it"
replaces = true
paths = ["web/src/library/**"]
direction = "docs/flows/<slug>/design/ui-B/library-shelf.png"
patch = ".implement-runs/<slug>/ui/B/library/round-directions/shelf/changes.patch"
passages = ["Tables", "Empty lists"]
states = [{ name = "library-02", shows = "four hundred books", size = "1280x800", theme = "light", must_fit = false }]
must_haves = [{ text = "the title stays readable at every width", by = "user" }]
parts = [{ use = "choose one of a few filters", part = "SegmentedControl", how = "reused", why = "the document names it for this use" }]
```

- `paths` lists the source files or globs the surface is built from, and is set with the draft. With `passages` it decides which area of the design home holds, and so the surface's grade, in every round.
- `by` is `user` or `drafter`. Only a `user` entry blocks.
- A state is one `name` in one `theme`, and that pair is unique within the milestone. Its captured name, `<name>` or
  `<name>+<theme>` as the capture report gives it, is what every later step and the critique block call it.
- `how` is `reused`, `extended` or `new`, each with its `why`.
- `replaces` says the surface exists today, so its states are captured before the first edit.
- `direction` and `patch` are a starting point. Nothing compares a build with them.
- The one row that builds the surface names it with the spec key `surface = "library"`.
- The record is set twice while planning: as a draft before directions are built, every must-have `by = "drafter"`, and
  again after the user's look, with the direction picked and the must-haves the user confirmed as theirs.

## The run directory

`.implement-runs/<slug>/ui/<milestone>/<surface>/`, local and never committed:

| Path | Holds |
|---|---|
| `before/` | The capture of today's surface, taken on the clean tree before the milestone's first launch, in those of its states the capture command lists there. A state it does not list is new: it is judged in a reading of its own, as below, called new on the page, and is no fault of `before/`. `today/` holds the same |
| `final/` | The capture after the gate |
| `round-<r>/` | One round, by the names below: its capture, and `changes.patch`, the diff of the builder's own files |
| `round-directions/<name>/` | For the directions round, each direction's capture, `changes.patch` and `notes.md`, and `today/`, the present screen's capture |
| `round-<r>/reading-<k>/a/`, `b/` ... | The candidates under neutral letters, their order reversed in reading 2, each with the surface's own states only: a size between the declared ones, which one side alone has, stays in the round's folder |
| `round-<r>/key.toml` | Which candidate is which. The critic is never told of this file |
| `round-<r>/critique.json` | What `plan critique read` made of the round. A round counts as read once this is there |

| Round | Opened by | Candidates |
|---|---|---|
| `directions` | The `ui-directions` Workflow, once the directions are built | Every direction and `today/`, up to four |
| `1` | The builder | Its capture and `before/` |
| `2` | The builder, once round 1 is read | Its capture and round 1's |
| `after-<n>` | The orchestrator, only when `final/` differs from the round that was to land; `n` is the number of the milestone's `[[look]]` rows so far in which any surface was answered `change`, the same for every surface, 0 at the first look | `final/` and that round |
| `change-<n>` | The builder of the row the n-th `change` answer minted | Its capture and the `final/` the user saw |

A surface that replaces one has `before/` as one more candidate in every round after the first, so that the build which
lands has been compared with the screen it replaces. `against` stays the comparison with the round before, and
`plan critique read` prints under `worse_states` each state where both readings call `before/` the better candidate.
A surface that is new has nothing to compare in round 1, so it gets one reading, with `a/` alone. No other round exists:
a builder has two, and one more for each time the user asks for a change.

A state `before/` does not hold would show the critic which candidate is new, so it is in neither reading that compares.
`open` lays out one further reading, numbered after them, with those states of the build alone as `a/`; in the directions
round it holds every direction and no `today/`. Only blockers, parts and remarks are taken from it.

When the user asks for directions to be drawn again, the planner first moves `round-directions/` and that round's critic
notes to `old-directions-<k>/` beside it and puts `today/` back, so the round opens with the new directions alone.

## The critique block

The critic writes `docs/flows/<slug>/notes/run/ui-<milestone>-<surface>-<round>-<k>.md`, beside the run notes, which
the lane check allows and the flow commit stages: one verdict line, then one fenced block with the info string
`toml ui-critique`, then prose.

```toml
better = "b"
order = ["b", "a"]

[[candidate]]
letter = "a"
dull = true
particular = "none"
bolder = "build the page around the shelf, and drop the filter bar into its heading"

[[candidate]]
letter = "b"
dull = false
particular = "the shelf the titles stand on"
bolder = ""

[[state]]
name = "library-02"
better = "b"
order = ["b", "a"]  # every letter, best first; the state's `against` and `worse_states` are read from it
why = "the titles read first"

[[blocker]]
candidate = "b"
state = "library-02"
kind = "rule"
quote = "Nothing scrolls sideways."
detail = "the table is wider than the window"

[[part]]
candidate = "b"
part = "Card"
verdict = "forced"
instead = "TableRow"
why = "the reader compares years down a column"

[[remark]]
text = "the count is louder than the title"
change = "text-muted on the count"
```

- `better` is the letter of a candidate it was given, or `none`; `candidate` in a blocker or a part is always a letter.
  `order` lists every letter, best first. There is one `[[candidate]]` for each letter: whether it is `dull`, what is
  `particular` to it, and in `bolder` one move, given for each dull candidate and for the last in `order`. The reader
  takes the build's own table for `dull` and `bolder`, since the critic does not know which candidate that is.
- `kind` is `break`, `rule` or `must-have`: a `break` names a `locator` that the capture check holds under `breaks`, or
  under a `covered` or `did-not-fit` fault, never one it lists as `evidence`; a `rule` gives a `quote`, a `must-have`
  repeats its `text`.
- `verdict` is `right`, `forced`, `needless-new` or `wrong-job`. At most three remarks count.

## Reading a critique

`tomlctl plan critique read` joins the readings of a round, turns `a` and `b` back into the candidates by the key, and
prints `blockers`, `refused`, `against`, `dull`, `bolder`, `parts`, `remarks`, `keep` and `next`:

- Every break the capture check finds in the surface's own capture is a blocker, whether or not a reading names it.
- A blocker is refused, with the reason, when its locator, quote or must-have is not where it says; when its rule does
  not block at the surface's grade; or when a reading names it on the other candidate alone.
- `against` is `better`, `worse` or `no-difference`; readings that disagree make `no-difference`.
- It also prints `states`: for each state its own `against`, joined from the readings' `[[state]]` entries in the same way.
  A state left out of a round because it did not change keeps the entry of the last round that held it, and its place in
  `worse_states`. In round 1 `against` is the comparison with `before/`, so a state `worse` there is carried into
  `worse_states`, and its `against` in round 2 is `no-difference`.
- `dull` needs both readings, or the only one.
- In every round that follows another, round 2, `change-<n>` and the round after the gate alike, a state that
  `tomlctl capture check --against` calls unchanged since the round before is left out of the readings and of
  `surface-args`, and `read` carries over its earlier verdict and blockers, and the parts of that round that no new
  reading names. When no state changed, `open` says so and the earlier critique stands.
- `next` is `bolder` when round 1 is being read and the surface is dull, `worse`, or holds a part both readings, or the
  only one, call other than `right`, and that version clears any blocker that stands too; `fix` when round 1 is being
  read, a blocker stands and none of these holds; `stop` when a blocker stands in any later round; `reread` when a
  reading has no block that can be read; else `done`. On `reread` no `critique.json` is saved, so the round is not read yet, and whoever
  opened the round asks the critic again for that reading, once. When it is unread a second time, `read --partial` takes
  the readings there are and names the missing one, and the finished look says so. The directions round
  gives no `next` but `reread`: it prints what was said of each candidate, and both readings' order of preference.
- `keep` is the round to land. In round 2 it is round 1 when round 1 has no blocker standing and round 2 is `worse` or
  has one.

## The version that landed and the other one

A builder leaves one version or two. `keep` of the newest round says which one stands in the tree, and so goes through
the gate. The other one is lost only to a blocker, never to the critic's preference.

A **version** is a build a builder saved: round 1, round 2 or a `change-<n>`. Each has its own `changes.patch`. A round
`after-<n>` is a capture of a version and never one itself, and has no patch.

- **What landed** is a version. It counts once its `changes.patch` is saved, read or not, since a build no critic read
  still stands in the tree. It is the newest `change-<n>` of the surface, or before any change round 2 when it is saved
  and unread, else the one of rounds 1 and 2 that `keep` of the newest read one names. Each answer `other-version` on the
  surface since then swaps the two, and any other answer leaves them as they are, so a `land` after a pick keeps the
  picked version.
- **The other version** is the one of rounds 1 and 2 that did not land. There is one only while all of these hold: both
  rounds are read, neither critique holds a blocker, the newest `after-<n>` that judged it holds none, and the surface was
  never answered `change` and not last answered `keep-old`, after which neither is in the tree. After a pick it is the
  version the user passed over, so a look taken again can still go back to it.
- **What a capture is compared with**, and what a critic asked again gets beside it, is the read round that judged the
  landed version last: the newest `after-<n>` whose `previous`, followed back through any earlier `after-<n>`, is the
  landed version, else the landed version itself. An `after-<n>` read before a pick speaks for the version the user passed
  over. A round `after-<n>` that is opened again is never compared with itself: the one before it is taken, as now.
- One helper in `tomlctl/src/plan/critique.rs` works out all three, and every reader goes through it. `tomlctl plan next`
  prints them under `surfaces`, one `{surface, landed, other_version, judged}` for each surface of the milestone it names
  that has a version saved, by the rounds' names, with `other_version` `null` where there is none and `judged` `null`
  where the landed version was never read.

The answer counts from the moment it is recorded. Until the row it mints is done, the tree still holds the version that is
now printed as `other_version`.

Which of the two the critic prefers is round 2's `against`: `better` is round 2, `worse` is round 1, and `no-difference`
is neither. Where it is `null`, the versions differ only in states the old screen never had, and the critic did not
compare them.

## The finished look

`[[look]]` in `plan.toml`, written by `tomlctl plan run look`, one row for each time the user looked:

```toml
[[look]]
milestone = "B"
at = 2026-12-23T16:00:00Z
answer = "land"
why = "Land it"
backlog = ""
surfaces = [{ id = "library", answer = "land", word = "no longer dull; the shelf carries it", blockers = [], departures = ["filters moved into the heading"], new_patterns = ["Shelf"] }]
```

- A surface's `answer` is `land`, `change`, `keep-old` or `other-version`. The row's own is `land` when every surface
  lands, else `change`. Landing a surface with a blocker standing needs a `backlog` id.
- `departures` and `new_patterns` come from the builder's run note, whose block gains the key `new_patterns`. After a pick
  a later answer on the surface, and the page, take both from the look that picked the version in place, since the
  builder's note speaks for the version that was taken out.
- `plan next` goes to the commit when the newest row for the milestone says `land` and is newer than its last passed
  gate. After a `change` with no row minted since, it goes to the step `change`, not back to the look.
- `keep-old` mints one row that takes the surface's change out, since the milestone is not committed yet. A file no other
  row of the milestone edits goes back as `HEAD` has it; a file another row edits too loses only this surface's own hunks.
  That row opens no round. When no surface of the newest row was answered `change`, the gate that passes after those files
  are back leads to the commit with no second look, since the user has already chosen.
- `other-version` picks the version that is not in the tree, and is refused for a surface that has none. It is no landing
  yet, so a look that holds it is a `change` as a whole. The builder's note tells of the version it left in the tree, so
  this answer gives `departures` and `new_patterns` itself and is refused without them. It mints one row that takes
  `other_version` out and puts `landed` in, as they are printed once the answer is recorded, by their saved patches. The
  patterns of the version it lands are written into the design document as for `land`. That row opens no round, and the
  gate that passes after it leads to the commit with no second look, as for `keep-old`. Before that commit the screen is
  captured again and compared with the picked version's own round, never with an `after-<n>`, so a changed screen the user
  has not answered for is shown to them again.
- **On the page** a surface with another version shows, for every state, the old screen where there is one, the version in
  the tree, and the other version, in that order. One sentence ahead of the pictures says which of the two the critic
  prefers, that it sees no clear difference, or that it did not compare them, and that the choice is the user's. Each state gives round 2's reason
  beside it. What the critic says is dull, particular or a wrong part is told of each version by its name, and a surface
  with one version reads as it did before.

## A test pair

A folder under `claude/skills/ui-critique/pairs/` named by a number, with `one/` and `two/`, each a source and its
capture, and `brief.toml`, which holds a surface's `job`, `states` and `must_haves` as above, with `grade`, `passages`
as a list of `{ name, text, firm }`, `firm` being true for a passage that blocks at every grade and left out otherwise, and `parts_table`, the text of an invented "Choosing a part". A pair that a
`[[break]]` entry in `pairs/answers.toml` names holds a planted break in the same form, one side broken and the other
clean.

`tomlctl plan emit surface-args --pair <dir> --reading <k> --out <dir>` prints from it the same object a real surface
gives, so a critic is asked the same way in both. Reading 1 calls `one/` candidate a, reading 2 calls it b, and the note
goes to `<out>/<pair>-<k>.md`.

`pairs/answers.toml` holds the answers, and no brief and no prompt names it. `better` is `one`, `two`, or `none` for a
pair with no real difference; `dull` and `wrong_part` list the sides they are true of:

```toml
[[answer]]
pair = "07"
better = "two"
dull = ["one"]
wrong_part = []
by = "user"
at = 2026-12-23

[[break]]
pair = "14"
broken = "one"
```

`tomlctl plan critique score --pairs <dir> --notes <dir>` joins the two readings of each pair as a round is joined, and
prints per pair the answer, what the critic said and whether they agree, then how many agree, how many planted breaks
a reading named as a blocker and how many clean sides a reading blocked by mistake. A break the capture check finds by
itself counts as neither here, since the score is the critic's. Agreement on `dull` and on parts is counted apart, each over the pairs the user marked. It
judges nothing: the pass mark is in the critic's own reference.
