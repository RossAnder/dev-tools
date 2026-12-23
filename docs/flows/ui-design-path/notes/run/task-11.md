Status: done — `tomlctl design looks` lists literal colours, sizes and radii outside the token files and shared parts, and counts what it cannot read

```toml run-note
files_touched = [
  "tomlctl/src/design/looks.rs",
  "tomlctl/src/design/mod.rs",
  "tomlctl/src/cli/types/design.rs",
  "tomlctl/tests/design.rs",
  "tomlctl/tests/output_options.rs",
  "claude/skills/tomlctl/references/design.md",
]

[[deviations]]
what = "the report has a third key, `warnings`: a --path that matches no file, a file too large, binary or unreadable, and what git could not list"
why = "each would otherwise give an empty list that reads as a clean one; `design check` already prints warnings this way"

[[deviations]]
what = "without --path, `.claude/` and `docs/flows/` are left out, as `sweep` does; a --path into them reads them"
why = "flow records hold mock pages, which are no screens of the project"

[[deviations]]
what = "a utility class is listed when its value holds a colour or a px, rem or em size, so `w-[320px]` is and `grid-cols-[1fr_auto]` is not"
why = "the report is about colours, sizes and radii; listing every class with a value would bury them"

[[deviations]]
what = "outside a stylesheet a hex word counts only as a whole string or on a property that holds a colour"
why = "`href=\"#add\"`, a selector and an issue number look the same; the alternative, every hex word, would list them"

[[deviations]]
what = "in QML also `font.pointSize`, the four corner radii, and 1 passed over as 0 is; a number in arithmetic, as `height / 2`, is not listed"
why = "they are the same looks under another name, 1 is the 1px of the other kinds, and a sum follows what it is built from"

[[deviations]]
what = "one entry per declaration, at its first literal size, with `kind` one of colour, size, radius and class"
why = "the detail names the key and not its values; four entries for one padding say nothing more"

[[tangential]]
kind = "debt"
area = "claude/skills/tomlctl/SKILL.md"
summary = "The tomlctl skill, tomlctl/README.md and references/capabilities.md do not name `design looks`"
why = "an agent choosing a verb from the skill's table does not learn of it; the three files are held by other tasks, and `design passages` is missing from them too"
proposal = "name `design looks [--path <path>]...` beside `design passages` in the skill's table row and list entry, the README's command list and the `design_home` rows"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 11"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast -E 'test(/^design::/) + test(/every_leaf_command|every_case_honours_the_output_options::core/)'"
result = "pass"
```

## What changed

- `tomlctl/src/design/looks.rs`: the search. It blanks comments, then values built from a token, and looks for
  classes, colours and sizes in what is left, by kind of file. Its unit tests hold the cases of each kind.
- `tomlctl/src/design/mod.rs`, `tomlctl/src/cli/types/design.rs`: the verb. The refusal without a declaration is
  now one function, shared with `design passages`.
- `claude/skills/tomlctl/references/design.md`: the verb, its kinds, what is no look and what it does not see.
- Tests in `tomlctl/tests/design.rs`, and a case with a small stylesheet in `output_options.rs`.

## For the tasks that build on this

- The search goes by pattern and is no parser. It does not see a colour name outside QML, a bare number in a JSX
  style object (`padding: 12`, which some libraries multiply by a token), or a size on `width`, a custom property
  or any other property the plan did not name. The reference says so.
- Tried by hand on a copy of this repository's own HTML and QML capture fixtures, which give 329 looks in 33 ms.
  The first 60 were read and are all real. No private project was tried.
