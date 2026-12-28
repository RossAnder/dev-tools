Status: done — the plan check, the plan view and the review find a brief section by one heading and fence rule

```toml run-note
files_touched = ["tomlctl/src/plan/check.rs", "tomlctl/src/plan/view.rs", "tomlctl/src/review/add.rs", "tomlctl/src/review/target.rs", "tomlctl/tests/review_plan_records.rs"]

[[deviations]]
what = "the shared reader returns every section with the title, and the review alone refuses a title held twice"
why = "the plan view shows the first of two sections with one title; a reader that refused would have made it say the brief states nothing there"
means = "the detail's function that itself refuses a title held by two headings"

[[provides]]
symbol = "plan::check::sections_titled"
path = "tomlctl/src/plan/check.rs"
use = "every section of a document with a given title, as the byte offset and exact text of its body"
changed = ""

[[provides]]
symbol = "review::target::brief_section"
path = "tomlctl/src/review/target.rs"
use = "the one brief section a review target names, or the refusal of none or several"
changed = "a heading matches whatever its capitals or punctuation, and a longer fence no longer closes early; two headings that differ only in those now count as a title held twice"

[[reuse]]
need = "find a brief section by its title"
found = "tomlctl/src/plan/check.rs Outline"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 89"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(sections_are_found_by_title) + test(a_title_held_twice_gives) + test(a_brief_title_held_twice) + test(a_brief_section_) + test(digest_names_the_brief_sections)'"
result = "pass"
```

## What changed

- `tomlctl/src/plan/check.rs`: `sections_titled` reads sections over the same `Outline` the plan check uses. A repeat of the title nested inside its own section stays part of the body, as the review had it. `Outline` now holds each heading's unnumbered slug beside its anchor, and the end of a section and the offset of a line are each worked out in one place. `design_section_in` uses both; its result is the same for text with LF endings, which is what every caller of its offset passes.
- `tomlctl/src/plan/view.rs`: `brief_section` takes the first section `sections_titled` finds, trimmed. Its own heading and fence loop is gone, and what it prints is unchanged.
- `tomlctl/src/review/target.rs`: `brief_section` calls `sections_titled` and keeps its two refusals, word for word. `review apply` reads through it, so it follows the same rule.
- `tomlctl/src/review/add.rs`: `section_spans`, `heading_level` and their unit test are deleted.
- Tests: `a_brief_heading_in_other_capitals_takes_a_finding` drives `review add` on a brief headed `## Success Criteria`. Unit tests cover the longer fence, the nested repeat, offsets with CRLF, and the refusal of a title held twice.

The plan check still goes through `Outline::section` for its own sections. It takes the first heading with the same slug over the same outline, so it is the same rule.
