Status: done — the finished page shows both versions of a surface in every state, and says which one the critic prefers and that the choice is the user's

```toml run-note
files_touched = [
  "tomlctl/src/plan/page.rs",
  "tomlctl/tests/plan_page.rs",
  "claude/skills/tomlctl/references/plan-surface.md",
]

[[deviations]]
what = "page.html and the stored example plan-page.html are unchanged"
why = "the column count is already a variable and the narrow layout already stacks the pictures, and the page of a surface with one version reads as before, so the stored example still matches"
means = ""

[[deviations]]
what = "the sentence ahead of the pictures names the preferred version and points to the reasons beside each state, and does not repeat them"
why = "a build's critique holds reasons for each state only, none for the whole; the pointer is left out when round 2 gave no reason"
means = ""

[[deviations]]
what = "a state whose picture was the same in both builds is said to have been the same when the critic read them, with round 1's reason under its own reading's name"
why = "round 2 does not judge an unchanged state, so it has no reason of its own there"
means = ""

[[deviations]]
what = "parts the critic objects to in the other version have no column for the builder's answer"
why = "the recorded note speaks for the version in place, so an answer from it beside the other version would be wrong"
means = ""

[[provides]]
symbol = "Shown::rival, Rival"
path = "tomlctl/src/plan/page.rs"
use = "the other version of a surface with its pictures, its critique and round 2's, and what they say of the two"
changed = ""

[[provides]]
symbol = "critic_word"
path = "tomlctl/src/plan/page.rs"
use = "the critic's word on a surface, or on one of two versions by its name"
changed = ""

[[provides]]
symbol = "Shown::noted"
path = "tomlctl/src/plan/page.rs"
use = "the departures and new patterns of the version in place, from the look that picked it and the builders' notes"
changed = "after a pick the page tells what the look recorded, where it said that no note was recorded"

[[reuse]]
need = "which version landed and which other one there is"
found = "tomlctl/src/plan/critique.rs Versions::now"
did = "called"

[[reuse]]
need = "what the look that picked a version recorded of it"
found = "tomlctl/src/plan/schema_look.rs last_pick"
did = "called"

[[reuse]]
need = "the notes that speak for the version in place"
found = "tomlctl/src/plan/run_look.rs attempts_building"
did = "called"

[[reuse]]
need = "the critic's word on one version"
found = "tomlctl/src/plan/page.rs critic_word"
did = "extended"

[[reuse]]
need = "what a letter stood for, by the names of the two versions"
found = "tomlctl/src/plan/page.rs Told"
did = "extended"

[[reuse]]
need = "a version's pictures cut to the surface's own states"
found = "tomlctl/src/plan/page.rs Shown::shots"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 53"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^plan_page::/) | test(/plan::page::/)'"
result = "pass"
```

## What changed

- `page.rs`: when `Versions::now` gives an other version, the page opens with one sentence on the critic's preference, then its word on each version by name. Every state shows the old screen, "the version in place" and "the other version", with round 2's verdict and reasons. The headings below name the version they tell of, and the legend of the critic's letters uses the same two names. The preference goes by round 2's `against`, whichever version is in place.
- After a pick, departures and new patterns come from the look that recorded it, with those of any later change added.
- `plan_page.rs`: six tests, one for each accept check, on a surface built twice.
- `plan-surface.md`: what the finished page shows for two versions.

## For the reader

- The readings are still named "Round 2, reading 1", as on every page. The versions themselves are never named by a round.
- The two-version page was checked through its markup in tests and not looked at in a browser. Its layout uses the styles that already carry three pictures on the directions page.
- The first run of the task check failed on two wrong expectations in the new tests, which were corrected. The page itself was not changed for them.
- The table of new parts also lists the parts the surface's record plans as new, under the heading of the version in place, since the record does not say which version uses them.
