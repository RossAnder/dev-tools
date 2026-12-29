Status: done — a token path with brackets or `//` is exempt from `design looks`, and the nine cleanups and test gaps beside it are closed

```toml run-note
files_touched = [
  "tomlctl/src/design/mod.rs",
  "tomlctl/tests/design.rs",
  "tomlctl/src/tasks/surfaces.rs",
  "tomlctl/src/tasks/add.rs",
  "tomlctl/tests/plan_surface.rs",
  "tomlctl/tests/tasks_spec_add.rs",
  "tomlctl/src/plan/run_visual.rs",
  "tomlctl/src/plan/request.rs",
  "tomlctl/src/plan/gate/record.rs",
  "tomlctl/src/plan/run_look.rs",
  "tomlctl/src/plan/emit.rs",
  "tomlctl/src/capture/mod.rs",
  "tomlctl/src/plan/critique.rs",
  "tomlctl/src/plan/critique_score.rs",
  "tomlctl/src/plan/page.rs",
  "claude/skills/tomlctl/references/plan-critique.md",
  "tomlctl/tests/plan_critique.rs",
]

[[deviations]]
what = "The `dull` row of plan-critique.md leaves out the sentence on a round where only new states were read, and keeps the one on `null` under `--partial`"
why = "`word_of` now carries all five keys of the word from the round before, so `particular` and `bolder` are no longer empty then; the page already says so under the table"
means = "the cell text given in the detail of F229"

[[deviations]]
what = "No case for a stray key `bettr` in an `[[answer]]` was added, and the `answers` case was left as it was"
why = "Task 63 already pinned both: the table expects \"unknown key `answers`\" and \"answer[0]: unknown key `worse`\". Only the pair answered twice was missing"
means = "the edit given in the detail of F243"

[[provides]]
symbol = "capture::Asked"
path = "tomlctl/src/capture/mod.rs"
use = "say which capture directory and states `capture::measure` judges"
changed = "callers of `measure` build this in place of the clap args"

[[provides]]
symbol = "Grade::known"
path = "tomlctl/src/design/mod.rs"
use = "list every design grade in a refusal"
changed = "the refusal of a pair's brief reads \"`grade` must be one of placeholder, forming, settled\""

[[provides]]
symbol = "PathGlob::matches"
path = "tomlctl/src/design/mod.rs"
use = "whether a path is matched by an entry of design.toml"
changed = "an entry of `tokens`, `parts` or an area's `paths`, and a `--path` of `design looks`, also matches the path it spells out, so brackets and doubled slashes work"

[[provides]]
symbol = "run_look::object_of"
path = "tomlctl/src/plan/run_look.rs"
use = "read a plan verb's JSON payload as an object with known keys only"
changed = "visible to the other plan verbs; what it says is unchanged"

[[reuse]]
need = "refuse stray keys in a surface row and a task spec"
found = "tomlctl/src/items/ndjson.rs unknown_keys"
did = "called"

[[reuse]]
need = "check a payload is an object with known keys"
found = "tomlctl/src/plan/run_look.rs object_of"
did = "extended"

[[reuse]]
need = "compare a path with an entry as written, letter case folded"
found = "tomlctl/src/generated.rs path_key"
did = "called"

[[reuse]]
need = "the arguments of a capture check without clap"
found = ""
did = "new"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 64"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast -E 'test(/^(design|plan_critique|plan_surface|tasks_spec_add)::/)'"
result = "pass"
```

## What changed

- `design/mod.rs`: `PathGlob` keeps the `path_key` of its entry and matches it as well as the glob. `Grade::known` lists the grades, used here and in `plan/emit.rs`. A new test in `tests/design.rs` holds a bracketed token file, a `//` one and a file that is still reported.
- `tasks/surfaces.rs`, `tasks/add.rs`: stray keys go through `items::unknown_keys`, so a refusal names all of them, in the form "`spec: unknown key ...`" in place of "unknown field ... in `spec`". The tests in `plan_surface.rs` and `tasks_spec_add.rs` follow.
- `plan/run_visual.rs`, `plan/request.rs`, `plan/gate/record.rs`: the payload is read by `run_look::object_of`. A payload that is no object is refused with "the payload must be a JSON object with ..." and the list of keys.
- `capture/mod.rs`: `measure`, `check` and `check_states` take `Asked`, built from the clap args in `dispatch` alone. `critique.rs`, `critique_score.rs` and `page.rs` build it too.
- `plan-critique.md`: the `dull` row says which readings it rests on; the comment on `word_of` in `critique.rs` says the same.
- `tests/plan_critique.rs`: new tests for a state with a theme and one that must fit, and for a project with no design home, `surface-args` included; the directions test pins the dotted keys of `--select`; an answer given twice for a pair is refused.

The edits were checked against the code tasks 62 and 63 left in `read_build` and `Rival::preferred`. Every finding still held except the two parts named as deviations. The 138 tests of the four touched test modules pass.
