Status: done — `tomlctl design passages` prints single passages of any Markdown document by their opening words, and `design check` covers passages and the parts table

```toml run-note
files_touched = [
  "tomlctl/src/design/passages.rs",
  "tomlctl/src/design/parts.rs",
  "tomlctl/src/design/mod.rs",
  "tomlctl/src/cli/types/design.rs",
  "tomlctl/tests/design.rs",
  "tomlctl/tests/output_options.rs",
  "claude/skills/tomlctl/references/design.md",
]

[[deviations]]
what = "a bold word that a wrapped line happens to begin with is no start: inside a paragraph, only a line after the end of a sentence or a hard break counts"
why = "taken literally, `line opening in bold` would silently cut a passage in the middle of a sentence; a bold line missed this way fails loudly as a name that opens nothing"

[[deviations]]
what = "a bullet opening in bold is no start, and neither is a numbered item nested in another list item or one that is only a link to a heading"
why = "a bullet does not open in bold, and as a start it would cut its list off the paragraph above; a nested item would end its parent; a table of contents would make every heading's name ambiguous"

[[deviations]]
what = "names match on whole words, and an item answers with or without its number"
why = "the design says opening words; `Table` should not mean `Tables`. The outline prints the number, so a printed name has to work as `--opens`"

[[deviations]]
what = "`design passages` fails with kind=not_found when there is no declaration, unlike `design show`"
why = "the caller asked for text that cannot be given; an exit of 0 would read as an empty answer"

[[deviations]]
what = "a table with no `parts` in the declaration gives a warning, not a failure per row"
why = "nothing says where the parts are, as for a terminal project whose parts are not files"

[[deviations]]
what = "`design check` also fails on two passages headed `Choosing a part`, on that passage holding no table with the four columns, and on a row naming no part in backticks"
why = "each would otherwise pass as a table with nothing in it"

[[deviations]]
what = "the heading test is a pattern of its own in passages.rs, not `atx_heading`"
why = "`atx_heading` is visible in the plan module alone and its file belongs to another task; the fence tracker is shared"

[[tangential]]
kind = "debt"
area = "claude/skills/tomlctl/SKILL.md"
summary = "The tomlctl skill, tomlctl/README.md and references/capabilities.md describe the design group as `design show` and `design check` only"
why = "an agent choosing a verb from the skill's table does not learn of `design passages`; the three files are held by other tasks"
proposal = "name `design passages --core|--outline|--opens <text>` in the skill's table row and list entry, the README's command list and the `design_home` rows, and say that `design check` covers passages and parts"

[[tangential]]
kind = "debt"
area = "tomlctl/src/capture/compare.rs"
summary = "`PathBuf` is imported and not used in a non-test build"
why = "every clippy run and build prints the warning"
proposal = "drop the import, or move it into the tests module if only they use it"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 10"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast -E 'test(/^design::/) + test(/^output_options::(every_leaf|every_case_honours_the_output_options::core)/)'"
result = "pass"
```

## What changed

- `tomlctl/src/design/passages.rs`: splits a document into passages, finds one by name, cuts a long one and
  prints the outline. Front matter, fenced blocks and HTML comments hold no starts.
- `tomlctl/src/design/parts.rs`: the one parser of the "Choosing a part" table and its `Internal:` line.
- `tomlctl/src/design/mod.rs`, `tomlctl/src/cli/types/design.rs`: the verb, and the passage and parts checks.
  `design check` prints a new list, `warnings`.
- `claude/skills/tomlctl/references/design.md`: the verb, what a passage is, the table's form and the new
  problems.
- Tests in `tomlctl/tests/design.rs`, and a case in `output_options.rs`.

## For the tasks that build on this

- `Documents::read` then `find`, `headed` and `outline`, with `passages::report`, give the core passages, a
  surface's own and the outline. `Miss::detail` words a name that finds nothing or several.
- `PartTable::read` takes the text of the passage, so a test pair's `parts_table` can be read too. Its rows
  keep `not_for` and `use_instead`, which `design check` does not judge; their `allow(dead_code)` can go once
  something reads them.
- By the ranks in the design, a numbered item ends the bold passage before it, and a bold paragraph after an
  item belongs to that item until the next item or heading.
- Two headings with the same text cannot be told apart by name; the refusal lists both with their lines.
- The splitting was tried on this repository's `CLAUDE.md` and on test documents, not on the private
  documents the plan's notes measured.
