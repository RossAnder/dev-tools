# tomlctl — plan critique reference

The three `plan critique` verbs. `open` lays out one round of a [surface](plan-surface.md) for a critic
who is not told which candidate is new, `read` makes one verdict of the notes it wrote, and `score`
counts a critic's notes on the stored test pairs against their answers. The object a critic is given
for one reading is printed by `plan emit surface-args`, in [plan-engine.md](plan-engine.md).

## Contents

- [Rounds](#rounds)
- [`plan critique open`](#plan-critique-open)
- [The critic's note](#the-critics-note)
- [`plan critique read`](#plan-critique-read)
- [What may block](#what-may-block)
- [`plan critique score`](#plan-critique-score)

## Rounds

A round's files are under `.implement-runs/<slug>/ui/<milestone>/<surface>/round-<round>/`, below called
the surface's folder and the round's.

| Round | Candidates | Refused while |
|---|---|---|
| `directions` | Every folder of the round holding a capture of the surface's states, and `today/`: four at most | No folder holds one |
| `1` | The capture in the round's folder, and `before/` | |
| `2` | Its capture and round 1's | Round 1 has no `critique.json` |
| `after-<n>` | `final/` and the version that landed, as last judged. `n` is how many of the milestone's looks asked for a change | `n` is another number, or no round before it is read that judged that version |
| `change-<n>` | Its capture and `final/` | Fewer than `n` looks asked for a change |

No other round exists, and one that is read does not open again, so a builder has two builds and one
more for each change the user asks for. Only `after-<n>` opens again, when `final/` has changed since or
the user took the other version. It is then compared with the round before it, never with itself.

`before/` and `today/` are candidates only for a surface with `replaces`, and in every round. Which
version landed, and which round judged it last, is worked out from the rounds before this one and the
user's looks as [`plan next`](plan-next.md#the-version-that-landed) does, so a build that was given up is
never compared with.

## `plan critique open`

Copies each candidate's pictures, grids, `geometry.json` and `capture.json`, cut to the surface's own
states, into `reading-1/<letter>/`, and into `reading-2/<letter>/` with the order reversed. The order
comes from a hash of the slug, milestone, surface and round, so a round opened again is laid out alike.
`key.toml` says which candidate is behind each letter, and no critic is to read it.

```bash
tomlctl plan critique open --slug <slug> --milestone <id> --surface <id> --round <round>
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--milestone` | id | The milestone holding the surface. | required |
| `--surface` | id | The surface judged. | required |
| `--round` | round | One of the names above. | required |

It prints one object whose rows are `readings`:

```json
{"ok":true,"round":"1","old_screen":"compared","new_states":[],"unchanged":[],"stands":null,"version":null,"readings":[{"reading":1,"args":"--slug x --milestone B --surface library --round 1 --reading 1"},{"reading":2,"args":"--slug x --milestone B --surface library --round 1 --reading 2"}]}
```

`--get args` prints one line per reading, the flags `plan emit surface-args` takes for it.

- With one candidate there is one reading, with `a/` alone.
- `new_states` are the states the old screen's capture does not hold. They are in no reading that
  compares, and get one further reading of the build alone, or of every direction without `today/`.
- `unchanged` are the states that look the same as in the build that was to land, by the rule of
  [capture.md](capture.md#unchanged-states). They are left out, and `read` keeps what was said of them.
  When that is every state, `readings` is empty, nothing is laid out and `stands` names the round whose
  critique still holds.
- `version` is the round whose build `stands` shows: that round itself, or the one an `after-<n>`
  captured. It is `null` whenever `stands` is.
- `old_screen` is `compared`, `none` for a surface that replaces nothing, and `not-compared` for one
  whose old screen was never captured, which is laid out as a new surface.
- When the pictures differ from those of an earlier `open` of the round, the notes written on it are
  deleted, since they are about pictures that are gone.

A capture that lacks a state of the surface, or has a file that cannot be read, is refused.

## The critic's note

`docs/flows/<slug>/notes/run/ui-<milestone>-<surface>-<round>-<reading>.md`: one verdict line, then one
fenced block with the info string `toml ui-critique`, then prose.

| Key | Holds |
|---|---|
| `better`, `order` | The letter of the better candidate or `none`, and every letter, best first. `better` is the first of `order`. |
| `[[candidate]]` | One for each letter: `letter`, `dull`, `particular`, and `bolder`, one move, which a dull candidate must have. |
| `[[state]]` | One for each state: `name`, its own `better` and `order`, and `why`. |
| `[[blocker]]` | `candidate`, `state`, `kind`, `detail`, and the evidence: `locator` for a `break`, `quote` for a `rule`, `text` for a `must-have`. |
| `[[part]]` | `candidate`, `part`, `verdict` (`right`, `forced`, `needless-new` or `wrong-job`), `instead` and `why`. |
| `[[remark]]` | `text` and `change`. The first three count. |

`better`, `order` and `[[state]]` may be left out of a reading with one candidate. A note with no block,
an unknown key, or a letter, state or list that does not fit its reading is not read.

## `plan critique read`

```bash
tomlctl plan critique read --slug <slug> --milestone <id> --surface <id> --round <round> --partial
```

`--partial` takes the readings that can be read. The other flags are those of `open`.

While a note cannot be read it prints `{"round","unread":[{"reading","note","reason"}],"next":"reread"}`
and saves nothing, so the round still counts as unread. With `--partial` the same happens only when no
note at all can be read. Otherwise it prints the object below and saves it as the round's
`critique.json`:

| Key | Holds |
|---|---|
| `old_screen`, `unread` | As above. `unread` is empty unless `--partial` left a reading out. |
| `not_blind` | The `reading` and `note` of each note with a section `## Seen by mistake`, one under `unread` too, and `[]` for none. It changes no other key. |
| `previous`, `unchanged` | The round this build follows, and the states carried from it. |
| `against` | `better`, `worse` or `no-difference` beside the round before, or in round 1 beside the old screen. Readings that disagree make `no-difference`; `null` when there was nothing to compare with. |
| `dull`, `particular`, `bolder` | Whether every reading but the further one of new states calls the build dull, and what they say of it. A build read alone is told of too. `dull` is `null` when no such reading was heard, under `--partial`. |
| `against_old` | As `against`, over the whole surface beside the old screen, in every round. It may be `worse` while no state is. |
| `judged_on` | The states those readings showed, which the three keys above and `against_old` go by. |
| `carried` | There only when these five keys are the word of an earlier round, which it names: see below. |
| `states` | For each state its `name`, `against`, `new` and `why`, and `carried` with the round it was last judged in when it did not change. |
| `worse_states` | The states where every reading prefers the old screen. `null` when none is known and the comparison of some state was not heard. |
| `blockers` | `state`, `kind`, `evidence`, `detail`, and `by`: `capture`, `reading-<k>`, or `round-<r>` for one carried over. |
| `refused` | Each blocker that is none: its `candidate`, `reading` and `reason` beside what the critic gave. |
| `parts` | Each part named, with what was `said`, and `wrong` when every reading of the same states calls it other than right. When a state is `unchanged`, each part of the round before that no new reading names is listed too, with `carried`, the round it was said in, and does not count towards `next`. |
| `remarks` | `text` and `change`. |
| `keep` | The round to land: round 1 in place of round 2 when round 1 has no blocker and round 2 has one or is `worse`, else the round itself. |
| `next` | `bolder`, `fix`, `stop`, `reread` or `done`. |

`next` in round 1 is `bolder` when the build is dull, `worse` or has a `wrong` part, and that version
clears any blocker too; `fix` when only a blocker stands. In every later round it is `stop` while a
blocker stands. It is `done` otherwise. From the further reading of new states only blockers, parts and
remarks are taken.

The word on the whole build is `dull`, `particular`, `bolder`, `against_old` and `judged_on`, and goes by
the round:

- In an `after-<n>` with an `unchanged` state it is `carried` from the round before, since nobody rebuilt
  the surface and no critic saw all of it. Only states, blockers, parts and remarks are taken from the
  new readings, and `against` beside the capture before.
- In round 2 and a `change-<n>` it is new, and `judged_on` leaves out the `unchanged` states.
- In any round where only new states were laid out it is `carried`, since those say nothing of the whole.

The `directions` round has no `keep` and no `next` but `reread`. It prints `candidates`, each with its
`name`, `dull`, `particular`, `bolder`, `blockers` and `parts`; `orders`, each reading's `better` and
`order` by name; and `states` with the same for each state.

## What may block

- **A break.** Every entry `capture check` puts under `breaks` for the build blocks, named or not. A
  critic may also name a `covered` or `did-not-fit` fault, one without a locator by its kind. What the
  check lists as `evidence` never blocks.
- **A rule**, quoted from the design document or a file in its `also`. Marks, letter case and line breaks
  do not matter, and a single word is no quote. Under a `placeholder` grade only a rule inside a `firm`
  passage blocks. Under `forming` and `settled` every rule does, but one inside an area of a lower grade
  and in no `firm` passage. The grade is the one that holds for the surface's own area.
- **A must-have** of the surface, by its `text`, with `by = "user"`.

Any other kind is refused, and so is a blocker named only on another candidate than the build.

## `plan critique score`

```bash
tomlctl plan critique score --pairs <dir> --notes <dir>
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--pairs` | path | The folder of the test pairs, with `answers.toml`. | required |
| `--notes` | path | The `--out` the critic's notes on them went under: `<pair>-1.md` and `<pair>-2.md`. | required |

It takes no `--slug`, writes nothing and exits 0 whatever the count. The rows of its report are `pairs`,
each with the `answer`, what the critic `said` and whether it `agrees`:

| Key | Counts |
|---|---|
| `better` | `agree` and `of`, over every answered pair. An answer that changes with the order is `none`. |
| `dull`, `wrong_part` | The same, over the pairs whose answer marks a side. The sides named have to be the same ones. |
| `breaks` | `named`: the planted breaks a reading blocked with evidence that holds. One only the capture check finds is not counted. |
| `clean_sides` | `blocked`: the clean siblings a reading named any blocker on. |
| `unread` | The notes that could not be read. A pair with one agrees with nothing. |
| `not_blind` | The notes with a section `## Seen by mistake`, as `read` lists them. They are counted all the same. |
| `planted` | Each planted break, with `named` and `clean_blocked`. |
