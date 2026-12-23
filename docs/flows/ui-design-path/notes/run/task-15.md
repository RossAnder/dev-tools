Status: done — `tomlctl plan critique open|read|score` lays out a surface's round blind, decides by command what stops it, and counts a critic against the test pairs

```toml run-note
files_touched = [
  "tomlctl/src/plan/critique.rs",
  "tomlctl/src/plan/critique_score.rs",
  "tomlctl/src/plan/mod.rs",
  "tomlctl/src/plan/dispatch.rs",
  "tomlctl/src/cli/types/plan.rs",
  "tomlctl/src/cli/types/mod.rs",
  "tomlctl/README.md",
  "tomlctl/tests/plan_critique.rs",
  "tomlctl/tests/it.rs",
  "tomlctl/tests/capabilities.rs",
  "tomlctl/tests/output_options.rs",
  "claude/skills/tomlctl/SKILL.md",
  "claude/skills/tomlctl/references/plan-critique.md",
  "claude/skills/tomlctl/references/capabilities.md",
  "tomlctl/src/plan/surface_round.rs",
  "tomlctl/src/capture/mod.rs",
  "tomlctl/src/plan/surface_brief.rs",
  "tomlctl/src/design/passages.rs",
  "tomlctl/src/plan/run_note.rs",
  "tomlctl/src/plan/emit.rs",
]

[[deviations]]
what = "`open` prints one JSON object whose `readings` each hold `args`; `--get args` gives the one line per reading the detail asks for"
why = "every verb honours the output options, and a caller also needs the unchanged states and whether the earlier critique stands"

[[deviations]]
what = "a round that is read does not open again, except `after-<n>` when `final/` has changed since; `after-<n>` opens only for the n the looks give"
why = "without the first, a builder could lay out round 2 again for a third build; the after round belongs to the orchestrator, and a later gate can change its capture"

[[deviations]]
what = "opening a round again on changed pictures deletes the critic's notes on it"
why = "the note would be read as a verdict on pictures it never saw; key.toml holds a digest of the layout to tell the two apart"

[[deviations]]
what = "`open` copies `final/` into the folder of the after round"
why = "the next gate overwrites `final/`, and a later change round compares its states with that build"

[[deviations]]
what = "a note is unread when `better` is not the first of `order`, a dull candidate has no `bolder` move, or a letter or state is missing; an unknown kind of blocker is refused and not unread"
why = "each of the first would be a guess at what the critic meant; a remark dressed as a blocker has to be refused by the rule on what blocks"

[[deviations]]
what = "`against` is null where there was nothing to compare with"
why = "`no-difference` would say a comparison was made"

[[deviations]]
what = "a rule quoted by a single word is refused"
why = "one word stands somewhere in any document, so it would pass as a rule"

[[deviations]]
what = "in `score`, a planted break counts as named only with a blocker a round would take, while any blocker at all on the clean side counts against the critic; dull and wrong parts agree only when the same sides are named"
why = "the looser reading of each would let a critic that calls everything broken or dull pass"

[[tangential]]
kind = "debt"
area = "claude/skills/tomlctl/references/plan.md"
summary = "its opening paragraph and contents do not name `plan critique` or `plan surface`, whose references stand beside it"
why = "a reader who starts there does not find either; a later row of this milestone holds the file"
proposal = "name both with links to plan-critique.md and plan-surface.md"

[[tangential]]
kind = "debt"
area = "claude/skills/tomlctl/references/capabilities.md"
summary = "the feature table has no row for `plan_run_look`"
why = "the capability is listed by the binary and the README only"
proposal = "copy the README's row, with a link to plan-run.md"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 15"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast -E 'test(/^output_options::/) + test(/^capabilities::/) + test(/^plan_emit::/) + test(/^plan_view::/) + test(/^capture_check::/) + test(/^design::/) + test(/^plan_run_records::/) + test(/^plan::/) + test(/^plan_surface::/) + test(/^plan_critique::/) + test(/every_test_file/)'"
result = "pass"
```

## What changed

- `critique.rs` (new): `open` and `read`. The rules on what blocks, which build to keep and what comes next are pure
  functions with unit tests. The rounds before a round are walked back by each critique's `keep`, so a build that was
  given up is never compared with.
- `critique_score.rs` (new): `score`, on the same block reader, joining and blocker rules.
- `plan-critique.md` (new) is the reference; the skill, the README and the capability table name it. The capability is
  `plan_critique`.
- Tests: `tests/plan_critique.rs`, and cases for the three verbs in `output_options.rs`.

Request Q2 asked for seven files outside the task, all granted:

- `surface_round.rs`: the paths of `key.toml` and of a direction's folder.
- `capture/mod.rs`: the check's report without the fixture shapes, and a capture's files cut to given states.
- `surface_brief.rs`, `design/passages.rs`: where a quoted sentence stands, whether that is firm, and whether it is in
  an area less settled than the surface. Quotes match whatever the marks, letter case and line breaks.
- `run_note.rs`: the fence finder takes the info string, and the table readers are open to the plan module. What a
  worker's run note accepts is unchanged; two reasons for a malformed block are worded for both kinds of note.
- `emit.rs`: the lookups of a round and a surface are functions of their own. `surface-args` prints what it did.
- `capabilities.md`: the new row.

The hand-run selection ran 821 tests, all passing. The whole suite was not run. The compiler still warns of an unused
import in `tomlctl/src/capture/compare.rs`, already reported by earlier rows.

## For the rows that build on this

- The critic's agent has to be told: `order` names every letter and starts with `better`; a dull candidate must have a
  `bolder` move; every state of a comparing reading needs its `[[state]]`; every blocker names its state.
- A page can take the critic's word from `critique.json`: `particular`, `bolder` and each state's `why`. A `why` is the
  critic's own text and may speak of a candidate by its letter.
- `next` is `stop` whenever a blocker stands in round 2, also when `keep` goes back to a clean round 1, as the design
  says. `blockers` then lists round 2's.
- `score` was tried on made-up pairs only, since the stored set does not exist yet.
