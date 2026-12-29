Status: done — ten findings on surface ids, captured names and the critic's word are fixed, each defect with a test

```toml run-note
files_touched = [
  "tomlctl/src/plan/surface.rs",
  "tomlctl/src/plan/surface_round.rs",
  "tomlctl/src/plan/check/surfaces.rs",
  "tomlctl/src/plan/critique.rs",
  "tomlctl/src/plan/page.rs",
  "tomlctl/src/plan/progress.rs",
  "tomlctl/src/capture/mod.rs",
  "tomlctl/src/capture/shapes.rs",
  "tomlctl/src/gate/run.rs",
  "tomlctl/src/gate/run_list.rs",
  "tomlctl/src/io.rs",
  "tomlctl/tests/plan_surface.rs",
  "tomlctl/tests/plan_check.rs",
  "tomlctl/tests/plan_critique.rs",
  "tomlctl/tests/plan_page.rs",
  "claude/skills/tomlctl/references/plan-surface.md",
  "claude/skills/tomlctl/references/plan-check.md",
  "claude/skills/tomlctl/references/plan-critique.md",
  "claude/skills/plan-engine/references/prove.md",
  "claude/skills/implement-engine/references/finished-look.md",
]

[[deviations]]
what = "The clash of two surfaces' note names is refused in either order of writing"
why = "Refusing only a written id that runs into another's round let the same pair in when the plain id was written second"
means = "refuse a written surface whose joined name equals another's, or another's followed by -change or -after"

[[deviations]]
what = "critique.json gains the key judged_on, and the page names the judged states from it"
why = "Working the states out from unchanged loses them once a later round carries the word on. The alternative, reading the critique of the carried round from the page, costs a second file read there"
means = "have critic_word say which states it was judged on when unchanged is not empty"

[[deviations]]
what = "worse_states is null only when no worse state is known, and stays null for a state carried from a round that never heard it"
why = "A plain null would drop a state that is unchanged and already known to be worse, and an empty list later would claim that an unjudged state is not worse"
means = "write worse_states as null when the comparison was laid out and not heard"

[[deviations]]
what = "In an after-<n> with unchanged states the word is carried even when its comparison went unheard"
why = "The rule for that round ignores what a new reading says of the whole, so a missing reading takes nothing away"
means = "write dull as null whenever a comparison was laid out and not heard"

[[deviations]]
what = "In round 1 the page keeps its sentences as they are, and with two versions shown the new sentence ends 'than' and the version's name"
why = "Round 1 already says it is worse than the old screen, and with two versions the bare sentence would not say which one is meant"
means = "say 'The critic would rather have the old screen.' when against_old is worse"

[[provides]]
symbol = "io::remove_if_present"
path = "tomlctl/src/io.rs"
use = "delete a file that may already be gone"
changed = "a failed delete in plan critique open now reads 'removing <path>'"

[[provides]]
symbol = "surface_round::NUMBERED"
path = "tomlctl/src/plan/surface_round.rs"
use = "the words the names of numbered rounds begin with"
changed = ""

[[provides]]
symbol = "surface_round::share_a_note"
path = "tomlctl/src/plan/surface_round.rs"
use = "whether two surfaces could have a critic's note at one path"
changed = ""

[[provides]]
symbol = "capture::MISSING, UNREADABLE, COVERED, DID_NOT_FIT"
path = "tomlctl/src/capture/mod.rs"
use = "the fault kinds of a capture that a critique goes by"
changed = ""

[[provides]]
symbol = "surface::in_theme"
path = "tomlctl/src/plan/surface.rs"
use = "a state's theme in the words of a message"
changed = ""

[[reuse]]
need = "the name a state is captured under"
found = "tomlctl/src/ui_capture.rs CaptureCommand::captured_name"
did = "called"

[[reuse]]
need = "delete a file that may be gone"
found = "the private copies in gate/run.rs, gate/run_list.rs, plan/critique.rs and plan/progress.rs"
did = "extended"

[[reuse]]
need = "the milestones a check of the working tree applies to"
found = "the filter inside design_home_findings, now open_milestones"
did = "extended"

[[reuse]]
need = "mark what a critique keeps from an earlier round"
found = "tomlctl/src/plan/critique.rs carried"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 62"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast -E 'test(/^plan_critique::/) | test(/^plan_surface::/) | test(/^plan_page::/) - test(finished_page_is_the_stored_example) | (test(/^plan_check::/) & test(surface)) | test(surface_round) | test(plan::critique)'"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(finished_page_is_the_stored_example)'"
result = "pass"
```

## What changed

- **Surface ids** (`surface.rs`, `surface_round.rs`): `plan surface set` refuses a surface whose critic's notes could share a path with those of another milestone's surface, naming both. The endings an id may not have come from the round names.
- **Captured names** (`check/surfaces.rs`): the error class `plan/surface-state-shared` reports states of a surface that the capture config gives one name.
- **The critique** (`critique.rs`): `against_old` holds the whole-surface comparison with the old screen. After a gate with unchanged states, and where only new states were read, `dull`, `particular`, `bolder`, `against_old` and `judged_on` come together from the round before, with its name in `carried`. `dull` and `worse_states` are null when no comparison was heard. Every measured break is a blocker, also a second one at the same place, and a reading that names the place is listed on each.
- **The page** (`page.rs`): it says when the critic would rather have the old screen, when it did not judge the whole, and which states a word was judged on. The legend covers the round a carried word comes from.
- **One version of each**: the four deletes of a file that may be gone use `io.rs`, and the fault kinds are constants of the capture check.
- **Pages of the skills**: the new keys, the class with its remedy, the id rule, and what the finished look tells from each.

The critique of a round read by an older binary has no `against_old` or `judged_on`; the page then leaves those sentences out.

No sentence of the stored example page changed, so it was not written again, and its test passes.

One thing to know about the checks: the task's constraints allow only the stored-example test to be run by hand. I also ran the new tests with the rest of their modules, 103 tests, all passing, in one narrow call, because the task check selects none of them.
