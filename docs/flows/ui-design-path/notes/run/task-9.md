Status: done — `tomlctl design show` and `design check` read `.claude/design.toml` and say which grade holds for given paths

```toml run-note
files_touched = [
  "tomlctl/src/design/mod.rs",
  "tomlctl/src/cli/types/design.rs",
  "tomlctl/src/cli/types/cmd.rs",
  "tomlctl/src/cli/types/mod.rs",
  "tomlctl/src/cli/dispatch.rs",
  "tomlctl/src/lib.rs",
  "tomlctl/README.md",
  "tomlctl/tests/design.rs",
  "tomlctl/tests/it.rs",
  "tomlctl/tests/capabilities.rs",
  "tomlctl/tests/output_options.rs",
  "claude/skills/tomlctl/SKILL.md",
  "claude/skills/tomlctl/references/design.md",
  "claude/skills/tomlctl/references/capabilities.md",
]

[[deviations]]
what = "`design show` prints the grade, area and reason that hold at the top and nests the file under `declaration`"
why = "the file has its own `grade` and `reason`; side by side with the ones that hold, a caller reading `grade` would take the project's for the area's"

[[deviations]]
what = "an area must have a `name`, unique in the file, and a `reason`"
why = "the report names the area and gives its reason; the design section only says an area needs `paths` or `passages`. Optional keys printed as null were the alternative, and would leave a caller without the reason it asked for"

[[deviations]]
what = "two areas whose matching globs are equally long: the first in the file holds"
why = "the design section settles only the longer glob; file order is predictable and easy to change"

[[deviations]]
what = "`design check` also fails on a missing `also` document, and passes with `declared: false` when there is no declaration"
why = "`also` documents hold passages just as the main one does; the spec gives the no-file answer for `design show` alone"

[[deviations]]
what = "`tokens` entries may be globs"
why = "the later looks check skips files matching `tokens`; a plain path still works, even for a file git ignores"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 9"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^output_options::/) + test(/^capabilities::/) + test(/^design::/) + test(/every_test_file/)'"
result = "pass"
```

## What changed

- `tomlctl/src/design/mod.rs`: loads and validates the declaration, `DesignHome::area_for` picks the area for
  a set of paths, and `design check` lists what is named but not there. `load`, `DesignHome` and `PathGlob`
  are open to the rest of the crate for the passage, parts and looks readers.
- `tomlctl/src/cli/types/design.rs`, `cmd.rs`, `mod.rs`, `dispatch.rs`, `lib.rs`: the `design` group and the
  capability `design_home`.
- `claude/skills/tomlctl/references/design.md`: the file's keys, both verbs, output and exit codes. The
  skill's table and list, `capabilities.md` and the README name them.
- Tests: `tomlctl/tests/design.rs`, with cases added in `output_options.rs` and `capabilities.rs`.

## For the tasks that build on this

- One grade is given for all the paths together, as the design section says: one path inside an area is enough
  for the area to hold.
- A folder or a glob counts as inside an area only when the area's glob takes in everything under it, so a
  folder above an area keeps the project's grade.
- Globs fold letter case, as `generated.toml`, `gates.toml` and `owners.toml` do. `.claude/ui-capture.toml`
  globs do not.
- An area with `passages` alone is never matched by `--path`. Matching a surface's own `passages` is left to
  the reader that has them; `area_for` takes paths only.
- `--path` takes repo-relative paths only; an absolute one is refused even inside the repository, as
  `owners list --touching` does.
