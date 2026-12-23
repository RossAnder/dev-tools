Status: done — the worker view of a row that builds a surface prints all it has to keep, and `tomlctl plan emit surface-args` prints the one object a critic is given, for a surface and for a test pair

```toml run-note
files_touched = [
  "tomlctl/src/plan/surface_round.rs",
  "tomlctl/src/plan/surface_brief.rs",
  "tomlctl/src/plan/emit.rs",
  "tomlctl/src/plan/view.rs",
  "tomlctl/src/plan/mod.rs",
  "tomlctl/src/ui_capture.rs",
  "tomlctl/src/cli/types/plan.rs",
  "tomlctl/src/capture/mod.rs",
  "tomlctl/src/design/passages.rs",
  "tomlctl/src/design/parts.rs",
  "tomlctl/tests/plan_view.rs",
  "tomlctl/tests/plan_emit.rs",
  "tomlctl/tests/output_options.rs",
  "claude/skills/tomlctl/references/plan.md",
  "claude/skills/tomlctl/references/plan-engine.md",
]

[[deviations]]
what = "a new module, surface_brief.rs, chooses the grade, the area and the passages a surface is held to"
why = "the view and the critic's object need the same choice and the critique will need it too; surface_round.rs owns names and paths only, and either of the other two files would have had to export it"

[[deviations]]
what = "an area is found by the surface's paths first, and only when none matches by one of the surface's passages standing in one of the area's; the first such area in the file holds"
why = "the design says both keys decide the area and settles only the longer of two globs"

[[deviations]]
what = "a passage that stands inside a firm one is marked firm too"
why = "naming a whole section firm means the rules in it"

[[deviations]]
what = "a state has its theme in its captured name only when the project's `themes` is declared and the theme is not its first"
why = "the capture report names files so; with no `themes` declared the command cannot be told a theme"

[[deviations]]
what = "with no design declaration the critic's object has `grade = null` and no passages, and the view says the project declares none"
why = "a surface can be planned before a design home exists, and the alternative, a refusal, would leave such a surface with no critic"

[[deviations]]
what = "a design home or capture config that cannot be read is one line in the view and a refusal in surface-args"
why = "the view already treats a malformed generator or owner file so; a critic judging without the rules would give a verdict that looks whole"

[[deviations]]
what = "`shared_parts` is `{rows, internal}` as parsed, the same for a pair, and `outline` is an empty list for a pair and under a placeholder"
why = "the keys have to be the same in both forms, and the table has one parser"

[[tangential]]
kind = "debt"
area = "claude/skills/tomlctl/references/plan-surface.md"
summary = "it says a state with a theme is captured as `<name>+<theme>`"
why = "in the project's first theme the capture is called `<name>`, as the capture report and the code have it"
proposal = "say that the theme is added only when it is not the first of `themes` in .claude/ui-capture.toml"

[[tangential]]
kind = "debt"
area = "tomlctl/README.md"
summary = "the README's list of `plan emit` leaves and the tomlctl skill's table do not name `surface-args`"
why = "an agent choosing a verb from either does not learn of it; both files are held by other tasks"
proposal = "add `surface-args` with its two forms to both"

[[tangential]]
kind = "defect"
area = "tomlctl/src/plan/surface_round.rs"
summary = "two surfaces of one milestone named `x` and `x-change` or `x-after` can share a critic note: round `change-1` of the first and round 1 of the second are both `ui-B-x-change-1-1.md`"
why = "one critic would overwrite the other's note"
proposal = "have `plan surface set` or `plan check` refuse a surface id that ends in `-change` or `-after`"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 13"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast -E 'test(/^output_options::/) + test(/^plan_view::/) + test(/^plan_emit::/) + test(/^design::/) + test(/^capture_check::/) + test(/surface_round/) + test(/^capabilities::/)'"
result = "pass"
```

## What changed

- `surface_round.rs` (new): the names of the rounds, which of them a row opens, and every path of a round, its readings
  and its notes, those of a test pair included.
- `surface_brief.rs` (new): the grade that holds, the passages in full, the names of the rest, and the parts table.
- `emit.rs`, `cli/types/plan.rs`: the verb. Both forms fill one struct, which has no field for the direction, the
  builder's reasons or which candidate is new.
- `view.rs`: the Surface section, before the cited design sections.
- `ui_capture.rs`: reads `command` and `themes`, and gives a state its captured name.
- `capture/mod.rs`, `design/passages.rs`, `design/parts.rs`: small accessors, and two marks for unread fields dropped.
- The two references describe the section, the verb, its flags and its keys.

The files outside the task's own were asked for in request Q1: `surface_brief.rs`, `passages.rs`, `capture/mod.rs` and
`parts.rs` were all granted.

The wider hand-run selection ran 333 tests, all passing. The whole suite was not run.

## For the tasks that build on this

- `surface_round::SurfacePaths` gives `before`, `after_gate`, `round`, `patch`, `critique`, `reading` and `note`.
  `key.toml`, `today/`, `reading-<k>` as a pattern and reading a round back from a note's name are not there yet: each
  belongs in that module when it is first used.
- `surface_round::pair_sides` and `pair_note` are what scoring needs to join a pair's two readings.
- `surface_brief::held_to` gives the critique the grade and the firm passages. It does not say whether a quoted rule
  stands in an area of a lower grade; `Found::holds` answers that for two passages.
- A reading with no folder laid out is `not_found`, so `plan critique open` has to run first. `surface-args` was tried
  on folders the tests made, not on a layout that verb wrote, since it does not exist yet.
