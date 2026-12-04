Status: done — the tomlctl skill's output-options and capabilities tables moved into two references; SKILL.md is 26,335 LF characters

```toml run-note
files_touched = ["claude/skills/tomlctl/SKILL.md", "claude/skills/tomlctl/references/output-options.md", "claude/skills/tomlctl/references/capabilities.md"]

[[tangential]]
kind = "bug"
area = "claude/skills/tomlctl/references/output-options.md"
summary = "The per-command rows-and-header table has two rows run together: the agents audit row ends with '|| `blocks verify` | block | `ok` |', so the blocks verify row is not rendered as its own row"
why = "A reader looking up blocks verify's header fields will not find it as a table row; moved verbatim under this task's constraint, so it is left for a one-line fix"

[[checks]]
command = "test $(tr -d '\\r' < claude/skills/tomlctl/SKILL.md | wc -c) -lt 28000 && grep -q '^## Output options' claude/skills/tomlctl/SKILL.md"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"
```

## What changed

- `claude/skills/tomlctl/references/output-options.md` (new): the body of SKILL.md's `## Output options` and of `### Rows and header per command`, under `## Output options` and `## Rows and header per command`, with a short intro and a Contents list in the style of the other references.
- `claude/skills/tomlctl/references/capabilities.md` (new): the body of `## Feature-gate with tomlctl capabilities` and of its agent-context subsection, with an intro and a Contents list. The subsection heading became `##` in its own file; nothing outside the file linked to it.
- `claude/skills/tomlctl/SKILL.md`: each moved section keeps its heading (`## Output options`, `### Rows and header per command`, `## Feature-gate with tomlctl capabilities`), so `#output-options`, `#rows-and-header-per-command` and `#feature-gate-with-tomlctl-capabilities` still resolve, including review.md's link to `../SKILL.md#rows-and-header-per-command` that the cold read flagged. Each keeps a two-to-six-line summary and a link to its reference. Both new files are added to the References list. SKILL.md went from 49,876 to 26,335 LF characters (`tr -d '\r' < claude/skills/tomlctl/SKILL.md | wc -c`, 2026-12-04).

Moved text is verbatim except link targets: `references/<file>.md` became `<file>.md` (now a sibling), and `(#output-options)` in the capabilities text became `(output-options.md#output-options)`. Link text was left alone. I checked this by diffing each original span, with those link rewrites applied, against the new files: no other difference.

The dispatch tests passed, including `skill_markdown_links_resolve` and `skill_references_under_line_ceiling`.
