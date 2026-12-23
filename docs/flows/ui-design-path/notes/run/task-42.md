Status: done — each rule about a surface's looks, blockers and words now stands in one place

```toml run-note
files_touched = [
  "tomlctl/src/tasks/schema.rs",
  "tomlctl/src/tasks/surfaces.rs",
  "tomlctl/src/plan/schema_look.rs",
  "tomlctl/src/plan/run_look.rs",
  "tomlctl/src/plan/run_visual.rs",
  "tomlctl/src/plan/critique.rs",
  "tomlctl/src/plan/critique_score.rs",
  "tomlctl/src/plan/page.rs",
  "tomlctl/src/plan/surface_round.rs",
  "tomlctl/src/plan/next.rs",
  "tomlctl/src/plan/check/surfaces.rs",
  "tomlctl/src/plan/surface_brief.rs",
  "tomlctl/src/plan/emit.rs",
  "tomlctl/src/plan/view.rs",
]

[[deviations]]
what = "The test for dull is shared only as far as one reading: `Heard::calls_dull` gives none when the reading does not show the candidate. The build and the directions each still join the readings by their own rule"
why = "The build counts a reading that does not show it as not dull, and the directions skip one. One function for both would change the answer of one of them on such a reading; leaving both as they were would repeat the lookup"
means = "share the test for dull only if both keep their answer"

[[deviations]]
what = "`Shown::names` in `plan/page.rs` is renamed `state_names`"
why = "The accept check for the removed free function `names` also matched this method, which gives the names of a surface's states"
means = "the accept check on `fn names(`"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 42"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --lib -E 'test(/^plan::(page|critique|run_visual|surface_round|schema_look)::/) + test(/^tasks::surfaces::/)'"
result = "pass"
```

## What changed

- `tasks/schema.rs`: `lf_array` and `lf_arr_value` are open to the crate, and `Store::surface_of`
  stands beside `spec_for`.
- `tasks/surfaces.rs`: `BY_USER` and `HOW_NEW` are named here and `MUST_HAVE_BY` and `PART_HOW` are
  built from them. `put_texts` writes with `lf_arr_value` and still leaves out an empty list.
- `plan/schema_look.rs`: `newest_answer` gives the newest look that answers for a surface, with its
  entry. `lf_all` is gone.
- `plan/run_look.rs`: holds `check_keys`, which `plan/run_visual.rs` calls too.
  `attempts_building` joins rows by `surface_of` and keeps the rows minted for a change.
- `plan/critique.rs`: `Sorted::judge` judges a named blocker for the build and the directions. The
  three kinds, `place_of`, `entry_of` and the new `detail_of` are open to `plan/page.rs`.
- `plan/page.rs`: calls those, `newest_answer` and `passages::says`, and lists the kinds of its
  refusal from `KINDS`. The unit test on whole words now also covers a name in backticks.
- `plan/surface_round.rs`: holds `look_prefix`, `SIDES` and `Round::NAMES`. `plan/next.rs`,
  `plan/critique_score.rs` and `plan/emit.rs` read them.
- `plan/surface_brief.rs`, `plan/check/surfaces.rs`, `plan/view.rs`: take `BY_USER` from its new home.

## Where the page can answer differently

`passages::says` looks past Markdown marks, link targets and line breaks, which the task allows. It
also differs from the removed `names` for a part whose name begins or ends with a sign such as `+`:
it does not look at the letter beside that end, so it can find such a name inside a longer word.
