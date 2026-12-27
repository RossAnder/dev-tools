Status: done — `plan duplicates` prints a milestone's duplicate figures and the folders a larger cleanup is due for

```toml run-note
files_touched = [
  "tomlctl/src/plan/duplicates.rs",
  "tomlctl/src/plan/mod.rs",
  "tomlctl/src/plan/dispatch.rs",
  "tomlctl/src/plan/stage.rs",
  "tomlctl/src/plan/checkpoint.rs",
  "tomlctl/src/review/bounds.rs",
  "tomlctl/src/cli/types/plan.rs",
  "tomlctl/tests/plan_duplicates.rs",
  "tomlctl/tests/output_options.rs",
  "claude/skills/tomlctl/references/plan-duplicates.md",
  "claude/skills/tomlctl/references/plan-engine.md",
  "claude/skills/tomlctl/references/plan-next.md",
  "claude/skills/tomlctl/references/plan-store.md",
]

[[deviations]]
what = "An abandoned fix run is left out of the fix time, and an open one makes the time `not recorded`"
why = "An abandoned run carries when it was abandoned, which can be long after its work stopped. Counting it would overstate the cost; calling the whole time missing would hide the relaunch that did the work"
means = "The span of each `implement:<id>` run whose recorded `tasks` hold a minted row"

[[deviations]]
what = "A check that called for no fix prints `no fixes` and `fix_s` 0, but a check row that counts a fix no minted row made prints the fix time as not recorded"
why = "The first is a known zero; in the second the fix ran in another row, whose time is not known"
means = "The fix time as the detail defines it"

[[deviations]]
what = "A folder tripped more than once is listed once, with its highest count; files at the repository root count as the folder `.`"
why = "The cleanup runs once per folder, so one entry per folder is what a reader acts on"
means = "In the digest each entry has the folder, the count and what tripped it"

[[deviations]]
what = "A finding merged into another or replaced by a converted row is left out like one with `same_as`"
why = "`Finding::identity_links` holds all three links, and counting both rows would count one copy twice"
means = "Neither refuted nor superseded nor marked the same as another"

[[deviations]]
what = "A `check:` cell does not stop a run from being a copies-only search, as a `probe:` cell does not"
why = "The constraint counts lenses, and a check is none"
means = "None that holds a lens other than `duplication` or `doc-consolidation`"

[[tangential]]
kind = "debt"
area = "tomlctl/src/output.rs"
summary = "The refusal of an output flag on `plan duplicates` text does not name `--for digest`, as the one on `plan view` names its JSON form"
why = "A caller who passes `--select` is told no and not what to use instead"
proposal = "Add `plan duplicates` to `JSON_FORMS`, and to the text-output paragraph of `output-options.md`"

[[tangential]]
kind = "debt"
area = "tomlctl/src/review/fields.rs"
summary = "Cutting a line number off a `path:line` site is written several times: `instance_path` and `citation_path` here, `evidence_components` in `backlog/normalise.rs` and `parse_citation` in `review/query.rs`"
why = "They accept different suffixes: a column, a `#id`, a comma list"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 6"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^output_options::/) | test(/^plan_checkpoint::/) | test(review::bounds) | test(/flow_bounds|unreviewed/)'"
result = "pass"

[[provides]]
symbol = "bounds::duplication_reviews"
path = "tomlctl/src/review/bounds.rs"
use = "every finished code review with the stamps it covers, its duplication findings and whether it searched for copies alone"
changed = ""

[[provides]]
symbol = "bounds::folder_of"
path = "tomlctl/src/review/bounds.rs"
use = "the folder directly holding the file a `path:line` site names"
changed = ""

[[provides]]
symbol = "stage::SURVEY_PREFIX"
path = "tomlctl/src/plan/stage.rs"
use = "the run step prefix of a folder's survey, which holds up no milestone"
changed = ""

[[reuse]]
need = "cut the line number off a copy's site"
found = "tomlctl/src/review/fields.rs instance_path"
did = "called"
why = ""

[[reuse]]
need = "the commit stamps of a milestone's rows"
found = "tomlctl/src/plan/checkpoint.rs stamps_of"
did = "called"
why = ""

[[reuse]]
need = "which commits one review run covers"
found = "tomlctl/src/review/bounds.rs coverage"
did = "extended"
why = ""
```

## What changed

- `plan/duplicates.rs` (new): the verb. The three limits are named constants at its head.
- `review/bounds.rs`: the rule of `coverage` is now `run_covers`, which answers for one run. `coverage`
  keeps its name and signature, and still asks no later run about a stamp already covered.
  `duplication_reviews` and `folder_of` are new.
- `plan/stage.rs`: `survey:` is among the steps that hold up no milestone; `plan next` follows from it.
- `plan/checkpoint.rs`: `stamps_of` is visible to its sibling modules. Its output is unchanged.
- `cli/types/plan.rs`, `plan/dispatch.rs`, `plan/mod.rs`: the verb and its flags.
- `tests/plan_duplicates.rs`, `tests/output_options.rs`: the tests, and the new verb's two output cases.
- `plan-duplicates.md` documents the verb; `plan-engine.md`, `plan-next.md` and `plan-store.md` name the
  survey step.

Run on two flows of this repository with the built binary, the verb printed check and fix times for the
finished milestones of `ui-design-path`, whose duplicates were never recorded, and said the rest was
missing.
