Status: done — document.md says what a design document holds and what to put in `.claude/design.toml`; grades.md says what each grade changes

```toml run-note
files_touched = [
  "claude/skills/design-language/references/document.md",
  "claude/skills/design-language/references/grades.md",
]

[[deviations]]
what = "document.md says what to write in each key of .claude/design.toml, and links to the tomlctl design reference for the example and the refusals"
why = "claude/skills/tomlctl/references/design.md already holds the format, and a second copy would drift from it"

[[deviations]]
what = "the settled column gives the same blocking test and the same critic question as forming, and a sentence says what then differs"
why = "rule_refusal in tomlctl/src/plan/critique.rs treats the two alike, and so do the plan's decisions on dullness and on blocking"

[[deviations]]
what = "document.md advises naming Choosing a part, Rules, Layout and Tokens in `core`"
why = "a builder's view prints whole only the core, Character, Liked and disliked, area, surface and firm passages, so the part table would otherwise reach it by name alone"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 19"
result = "pass"
```

## What changed

`document.md` (new): the eight parts of a design document with who reads each, a section per part with invented examples, what an existing document gains, and what to write in each key of the declaration. It names the three headings `tomlctl` looks up by their exact words, and says to number rules or open them in bold, since a bulleted rule cannot be named alone in `firm`. Accessibility appears once, as a rule a project may choose to write.

`grades.md` (new): the table of the three grades, what dull means at each, what becomes of a new pattern, what a placeholder document needs, and the signs that a grade is out of date, to be told to the user and never acted on. That only the user changes a grade is said once, there.

The signs that a grade is out of date had no source in the plan beyond the instruction to name them. They are the author's proposal, drawn from what the finished look and the declaration record.
