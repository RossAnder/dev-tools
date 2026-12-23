Status: done — `capture check` names the unchanged states, the fixtures that drifted from the real data and the captures measured by an older script

```toml run-note
files_touched = [
  "tomlctl/src/capture/compare.rs",
  "tomlctl/src/capture/shapes.rs",
  "tomlctl/src/capture/mod.rs",
  "tomlctl/src/cli/types/capture.rs",
  "tomlctl/src/ui_capture.rs",
  "tomlctl/tests/capture_check.rs",
  "claude/skills/tomlctl/references/capture.md",
]

[[deviations]]
what = "The same difference in several elements of one array is one `shape` fault, naming the first path and counting the rest"
why = "One renamed key in a list of 200 rows would otherwise give 400 faults and bury any other. The cost: the later paths are counted and not listed"
means = "a key missing, a key the sample lacks and a value of another JSON type are each a fault"

[[deviations]]
what = "A `real` sample that is not there is `not-read` evidence; a `fixture` glob that matches nothing is the fault `missing`; a broken config, a bad JSON file or a `real` path outside the repository is `unreadable`"
why = "Real data may be kept out of a repository, so its absence cannot block. A glob that matches nothing means the declared check no longer checks, which must not pass quietly"
means = "none suggested; a choice the spec leaves open"

[[deviations]]
what = "Fixtures are listed through the existing `tracked_files`, so a fixture git ignores is not found, and `[[shapes]]` needs a git repository"
why = "The one directory walk that expands a glob is private to `gate/run_list.rs`, and a second copy would repeat it"
means = "a glob of JSON files"

[[deviations]]
what = "A picture with no geometry.json value on either side is not unchanged, and an unreadable geometry.json in the earlier directory leaves no state unchanged and is told as `not-read`"
why = "Calling it unchanged would keep a judgement nobody could have made. A grid needs no geometry, so two grids with none are compared by their bytes"
means = "whose geometry.json value is equal"

[[deviations]]
what = "Pictures and grids are compared byte for byte, not by a hash"
why = "Both files are at hand and no digest is stored, so a hash would add a step and nothing else"
means = "precedent tomlctl/src/integrity.rs, for hashing file bytes"

[[tangential]]
kind = "debt"
area = "tomlctl/README.md"
summary = "The usage line and feature row for `capture check` in the README, its row in the tomlctl skill, and references/capabilities.md do not name `--against`, `unchanged`, `[[shapes]]` or `old-probe`"
why = "Those files are outside this task. Nothing they say is wrong, but a reader of them alone would not find the new flag"
proposal = "Add `[--against <dir>]` to the README usage line and the skill's table row, and one clause to the `capture_check` feature rows"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 7"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^capture_check::/) | test(/^plan_check::.*(ui|capture)/)'"
result = "pass"
```

## What changed

- `tomlctl/src/capture/compare.rs`: `--against`. Only the states judged are compared, by picture, grid and `geometry.json` value. `capture.json` is not compared.
- `tomlctl/src/capture/shapes.rs`: compares each fixture with its sample. Its entries name no state, and `locator` is the fixture and the path inside it, such as `fixtures/rows.json: rows[1].title`. It runs on every check, whatever `--state` names.
- `tomlctl/src/capture/mod.rs`: calls both, prints `unchanged` only with `--against`, and tells of an `old-probe` from the constants `WEB_PROBE` and `QML_PROBE`.
- `tomlctl/src/ui_capture.rs`: `load_shapes`, with the file reading and glob rules shared with `load_paths`, whose behaviour is the same.
- `tomlctl/src/cli/types/capture.rs`, `references/capture.md`: the flag and the docs.
- `tomlctl/tests/capture_check.rs`: `against_`, `shape_` and `old_probe_` cases.

## For the work that builds on this

- Raising `PROBE_VERSION` or `WALKER_VERSION` in a script needs the matching constant raised in the capture module; an `old_probe_` test fails until both agree.
- A `probe` of a project's own script, a version newer than the shipped one, or no `probe` at all is not mentioned.
- A state can be `unchanged` while its `capture.json` differs, for example with a new logged error. That still shows as its own fault.
- A `.claude/ui-capture.toml` that does not parse is now a fault of `capture check`, which did not read it before.
- `--against` and `[[shapes]]` were run on small made-up directories only, not on a real project's capture.
