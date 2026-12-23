Verdict: No existing format carries a grade, areas graded differently and "which part for which job" together, so keep each project's own Markdown document unchanged, declare its path, grade and areas in a new `.claude/design.toml`, add one short "Choosing a part" section, and serve passages on demand, because today a task can only cite its own flow's `design/` files (`tomlctl/src/plan/check.rs:302`).

```toml sources
read_at = "0f5da302a2a4502c2d8dc624ae134dfcbf22b042"
dirty = ["docs/flows/ui-design-path/brief.md"]

[[source]]
path = "docs/flows/ui-design-path/brief.md"
line = 72
claim = "S12 to S16 and S21: one declared document, a grade, graded areas, who changes a grade, and which part serves which use"

[[source]]
path = "tomlctl/src/plan/check.rs"
line = 302
claim = "A design citation must resolve inside the flow's own design directory, so a project document cannot be cited"

[[source]]
path = "tomlctl/src/plan/check.rs"
line = 357
claim = "A cited section runs from its heading to the next heading of the same or a higher level, with no size limit"

[[source]]
path = "tomlctl/src/ui_capture.rs"
line = 11
claim = "Precedent for a per-project TOML declaration at a fixed path"

[[source]]
path = "claude/agents/ui-inspector.md"
line = 19
claim = "The judge is guarded from reading the capture declaration, so the design declaration cannot live there"

[[source]]
path = "claude/skills/dialogue/SKILL.md"
line = 33
claim = "A picker holds 2 to 4 options per question and rejects previews"

[[source]]
path = "claude/skills/plan-engine/references/ui-layout.md"
line = 35
claim = "A terminal question shows no image, so visual options need another surface"

[[source]]
url = "https://raw.githubusercontent.com/google-labs-code/design.md/main/docs/spec.md"
claim = "DESIGN.md format, version alpha: schema, section order, units, external references, unknown content"

[[source]]
url = "https://github.com/google-labs-code/design.md/blob/main/README.md"
claim = "DESIGN.md alpha status, lint rules and severities, export to DTCG"

[[source]]
url = "https://www.designtokens.org/tr/2025.10/format/"
claim = "Design Tokens Format Module 2025.10: value, type, description, deprecated, extensions"

[[source]]
url = "https://www.atlassian.com/blog/how-we-build/atlassians-design-md-is-here-what-we-learned-testing-portable-design-context-in-practice"
claim = "One vendor's comparison of a whole design file against guidance fetched on demand"

[[source]]
url = "https://react-spectrum.adobe.com/.well-known/skills/react-spectrum-s2/references/guides/component-decision-tree.md"
claim = "A component guide for agents, organised by the job and by pairs that get confused"

[[source]]
url = "https://storybook.js.org/docs/ai/best-practices.md"
claim = "Component summaries written as what the part is for and what to use instead"

[[source]]
url = "https://storybook.js.org/docs/ai/reference/manifests.md"
claim = "A component manifest generated from source; its schema is not a public API"

[[source]]
url = "https://design-system.service.gov.uk/community/component-lifecycle-statuses/"
claim = "A published status scheme that says what a trial status means for a user of the component"

[[source]]
url = "https://cdn.jsdelivr.net/gh/dominikmartn/hue@main/SKILL.md"
claim = "A skill that writes a design language: reference study, playback, direction and token confirmation"

[[source]]
url = "https://cdn.jsdelivr.net/gh/julianoczkowski/designer-skills@main/design-brief/SKILL.md"
claim = "A design interview: read the code first, recommend an answer, references and anti-references"

[[source]]
url = "https://raw.githubusercontent.com/Dammyjay93/interface-design/main/reference/system-template.md"
claim = "A skill's saved design file: direction, tokens, patterns with usage, dated decisions"

[[source]]
url = "https://raw.githubusercontent.com/anthropics/skills/main/skills/frontend-design/SKILL.md"
claim = "A general taste skill that lists common generated looks and lets the brief overrule them"

[[source]]
url = "https://spin.atomicobject.com/style-tiles-design-direction/"
claim = "Practice for choosing a visual direction: agreed adjectives, paired comparison, mixing elements"
```

## Answer

1. **What exists.** DESIGN.md gives tokens plus prose, DTCG gives token interchange, and published systems give "use this when, use that instead". None has a grade or graded areas.
2. **What ours holds.** In the document: character, numbered rules, choosing a part, where tokens live, open questions, references. In `.claude/design.toml`: path, grade, graded areas, and what to read first. Values stay in the project's token source.
3. **Planner** reads grade, areas, choosing a part and open questions. **Builder** reads rules, parts, token names and its surface's passages. **Critic** reads character, rules it can quote by id, and choosing a part.
4. **The private web project** (placeholder): declare the file where it is, select its look, token, font, motion and layout passages, leave out its flow-only ones, and add "Choosing a part".
5. **The private QML project** (settled): declare the file where it is, select its numbered principles as the core, add "Choosing a part", and reach everything else by passage.
6. **Reading a long one.** Core first (about 7 KB of 98 KB), then an outline (about 7 KB), then only the passages the surface needs. Headings alone do not work: one section is 52 KB.
7. **The interview.** Read the code first; take references one at a time, asking what to take and what to leave; play back what was found; compare specimens in pairs in a local HTML file; grade by area; write after every step.
8. **Not settled here:** which rules block under a placeholder. I suggest only rules the project marks as binding at every grade.

## Findings

- **Library/API or file**: DESIGN.md format, version `alpha`, CLI 0.4.0 (2026-07-27)
- **Source**: spec and README on GitHub, fetched 2026-12-23; Context7 `/google-labs-code/design.md`, "lint rules list and severities"
- **Evidence-grade**: high
- **Finding**: Borrow its shape for new documents, but do not require it or its front matter.
- **Details**: It has ten ordered sections, from Overview to Do's and Don'ts, and its `components` map holds style properties, not usage. It has no grade field. Dimensions are `px`, `em` or `rem`, and motion is `duration`, `delay` and a CSS `timingFunction`, so the QML project's springs and a terminal's cells have no typed place. Two ideas are worth taking: `omitted` with a reason, and the rule that unknown sections are preserved.
- **Counter**: The format is alpha; a later version with a status field, usage guidance and spring motion would reopen this.
- **Impact on plan / report**: A project may use a DESIGN.md file as its document. Our checks must accept any Markdown.

- **Library/API or file**: Design Tokens Format Module 2025.10 (Final Community Group Report, 28 October 2025, not a W3C Standard)
- **Source**: designtokens.org, fetched 2026-12-23, last part of the page not read; Context7 `/websites/designtokens_tr_2025_10`
- **Evidence-grade**: high
- **Finding**: Do not ask projects to convert tokens; record where the tokens live.
- **Details**: The format offers `$value`, `$type`, `$description`, `$deprecated` and `$extensions`. It has no component usage and no grade; a grade could only go in `$extensions`. The web project's tokens are CSS custom properties and the QML project's are a QML singleton plus a TOML palette, so a DTCG file would be a second copy that can drift.
- **Counter**: A project that must share tokens across tools would gain from a DTCG file, and could name it as its token source.
- **Impact on plan / report**: `tokens` in the declaration is a list of paths, on any stack.

- **Library/API or file**: `tomlctl/src/plan/check.rs:302` `design_path`, `tomlctl/src/plan/check.rs:357` `section`
- **Source**: both functions read; section sizes measured over the two private documents
- **Evidence-grade**: high
- **Finding**: `needs-plan`: a task cannot cite the project's design document today, and allowing it by heading alone would flood a worker.
- **Details**: `design_path` accepts only `design/*.md` inside the flow, as a guard against inlining arbitrary files. `section` returns everything up to the next heading of the same or a higher level, with no cap. The QML document's principles section is about 52 KB, and one numbered principle in it is about 44 KB. The safe opening is to allow exactly the declared document, resolved inside the repository.
- **Counter**: If briefs quote the passages they need, no citation support is required, at the cost of copies that go stale.
- **Impact on plan / report**: Either add a passage reader to `tomlctl`, or have the planner write passage references into the brief and let workers read line ranges resolved at dispatch.

- **Library/API or file**: Atlassian's test of a whole DESIGN.md, 15 June 2026
- **Source**: Atlassian engineering blog, fetched 2026-12-23
- **Evidence-grade**: medium
- **Finding**: Do not hand every agent the whole document; let it fetch the part it needs, and point it at real components.
- **Details**: Their 80 KB file was compared with guidance fetched on demand through an MCP server: about 30% against 80% of design context available, and 7.21 million against 3.75 million tokens on average. They also report that the file made agents more likely to re-create components than use the existing ones, which is one of the failures the user named.
- **Counter**: One vendor's internal test, which its authors call inconclusive, and the vendor makes the winning tool. I found no independent benchmark.
- **Impact on plan / report**: Supports layered reading, and part entries that name the real component rather than describe its styling.

- **Library/API or file**: proposed `.claude/design.toml`
- **Source**: precedent `tomlctl/src/ui_capture.rs:11`; guard at `claude/agents/ui-inspector.md:19`
- **Evidence-grade**: medium
- **Finding**: Declare the document in its own file, not in `.claude/ui-capture.toml` and not in the document's front matter.
- **Details**: The judge is guarded from the capture declaration, and a project can have a design before it has a capture command. One small file keeps a grade change to a one-line diff the user can confirm, and leaves an existing document untouched. The key names below are a proposal.
- **Counter**: Front matter would keep the grade beside the text it grades. It would suit new documents, but it needs a front-matter reader and an edit to every existing one.
- **Impact on plan / report**: New config reader, its check, and a line in the pre-flight or plan check when a UI plan finds no declaration.

```toml
document = "docs/DESIGN.md"
grade = "settled"                  # placeholder | forming | settled
graded_on = 2026-12-23
reason = "<the user's words>"
tokens = ["<path to the token source>"]
parts = ["<glob of the shared components>"]
core = ["<passage>", "<passage>"]  # always read; a heading or a passage's opening words
also = ["<path to a companion document>"]

[[area]]
name = "weather charts"
grade = "forming"
paths = ["<glob>"]                 # or passages = [...], for an area that is a topic, not a place
reason = "<the user's words>"
```

- **Library/API or file**: the grade's meaning, for `docs/flows/ui-design-path/brief.md:76` (S14)
- **Source**: brief S12 to S16; GOV.UK component statuses, fetched 2026-12-23
- **Evidence-grade**: medium
- **Finding**: Define each grade by what an agent does under it, not by how finished the design looks.
- **Details**: GOV.UK's trial status works this way: it says the component is usable, may change substantially, and may mean further work for whoever adopts it. The table is my proposal from the brief; the brief does not define `forming`. An area's grade replaces the project's grade for the surfaces or topics it names, and where two areas match, the narrower one wins.
- **Counter**: If the user wants `forming` to behave as one of the other two, the middle column goes and two grades are enough.
- **Impact on plan / report**: `forming` needs the user's confirmation.

| | placeholder | forming | settled |
|---|---|---|---|
| Directions vary in | layout | layout, and the look of open areas | arrangement only |
| Look comes from | simple tokens and shared parts | settled areas as written, open areas explored | the document |
| Critic asks | is it clear, does it do its job | that, and does it fit the character so far | does it have the character, is it the best shape |
| Rules that block | only those marked binding at every grade | those, and rules of settled areas | every numbered rule |
| A new pattern | needs a reason; keep it cheap to restyle | proposed for the document | named as new at the finished look |

- **Library/API or file**: "Choosing a part", a new section in each document, for `docs/flows/ui-design-path/brief.md:93` (S21)
- **Source**: React Spectrum's agent guide, Storybook best practices and Carbon's notification usage page, fetched 2026-12-23; part names counted in both private projects
- **Evidence-grade**: high
- **Finding**: Both documents describe parts by their properties or by surface; neither has a table from the job to the part, which is the gap behind forced, needless and misused components.
- **Details**: The useful published form starts from the job: "Choose `TableView` if the user needs to compare fields across columns", with a paragraph per confusable pair. One row per job is enough: job, part, not for, use instead. Properties stay in the source. The web document lists 18 of 21 shared components, and one it lists is described with an animation its own motion section says was removed. The QML document names about 7 of 21 shared widgets; three it never names are each used in 10 or more files.
- **Counter**: Name counts are text matches over one shared directory per project; parts kept elsewhere were not counted.
- **Impact on plan / report**: Add a check that every file matching `parts` has a row or is marked internal, and that every row's part exists. This is what keeps the inventory true.

- **Library/API or file**: the private web project's document (placeholder), 26.6 KB, 322 lines
- **Source**: read in full 2026-12-23
- **Evidence-grade**: high
- **Finding**: It carries over by declaration plus one added section; nothing needs rewriting.
- **Details**: Its opening already says what a placeholder is: values are a starting point the owner will redesign, while names and shapes are the contract. Its core is Look, Tokens, Fonts, Motion and the no-sideways-scrolling passage. Leave out Mock pages and Spec invariants (about 6.5 KB), which served one finished flow. It sits in that flow's folder, and three files outside the folder point to it, so declare it in place; moving it is a separate small change.
- **Counter**: If finished flow folders are ever pruned, it must move first.
- **Impact on plan / report**: Suggested area to put to the user: layout rules as `settled`, since a source test already enforces them. Add the three missing parts and correct the stale one when the section is written.

- **Library/API or file**: the private QML project's document (settled), 97.9 KB, 1,466 lines
- **Source**: read in full 2026-12-23
- **Evidence-grade**: high
- **Finding**: It carries over the same way, and its 15 numbered principles already serve as rule ids.
- **Details**: The project's agent notes already call the document canonical, and its lint script cites a principle by number. The core is the opening sentence, the short principles, the text-and-motion rule and "What does not transfer". Two companions belong in `also`: a text-layout guide and a theme guide. The document already marks some places as open: a card called a prototype, a candidate marked as direction only, and readings kept "until a design pass".
- **Counter**: Those phrases are the document's words, not grades; only the user can turn them into areas.
- **Impact on plan / report**: The design session should offer these as candidate areas rather than ask an open question.

- **Library/API or file**: cheap reading of a long document
- **Source**: a scratch script over the QML document, 2026-12-23
- **Evidence-grade**: high for the measurements, medium for the design
- **Finding**: Index by passage, not by heading: a heading, a numbered item, or a line that opens with bold words.
- **Details**: That rule split the 98 KB document into 100 passages with no edits. The outline is about 7 KB. Four passages exceed 4 KB, and the largest is about 11 KB. The core lines come to about 7 KB, and one card's two passages to about 5 KB, so a builder reads roughly 12 KB instead of 98 KB. Select a passage by its opening words, never by line number, since the file changes often, and report a selector that matches nothing or more than one.
- **Counter**: A document with neither bold openings nor headings would fall back to whole sections, and a rule that applies to a surface but sits in another passage is missed unless it is in the core.
- **Impact on plan / report**: The outline and passage reader is one small verb. The surface brief lists the passages, so builder and critic read the same ones.

- **Library/API or file**: running the design interview
- **Source**: the `hue`, `design-brief` and `interface-design` skills and the style-tiles article, fetched 2026-12-23; `claude/skills/dialogue/SKILL.md:33`
- **Evidence-grade**: medium
- **Finding**: Run it as seven steps that each leave the draft document saved, so a long session can stop and resume.
- **Details**: The sources agree on reading the code before asking, playing findings back with their contradictions, and confirming direction before values. The style-tiles article advises agreeing adjectives first, then comparing two options at a time by gut, then swapping single elements, because open feedback goes badly. The order below is my assembly of them, not a tested procedure.
  1. Read the code: tokens, shared parts and their use, current captures. Ask nothing the code answers.
  2. Ask in chat for links, images and dislikes. For each: what to take, what to leave.
  3. Study each one. For a link, capture the page and read computed styles, since text fetches miss radii and accents. For an image, look at it. Keep measured, seen and guessed apart.
  4. Play it back: what the references share, where they contradict each other or the code. Agree three to five character words, each with what it rules out.
  5. Show two or three specimens in one local HTML file, built from real parts and content. Compare in pairs, then mix. Skip this for a placeholder.
  6. Go area by area: colour, type, density and shape, motion, parts. Recommend an answer each time, and ask for that area's grade.
  7. Write the document, read the rules and grades back, and save on the user's confirmation.
- **Counter**: These are practitioner sources; I found no study comparing ways to run such an interview with an agent.
- **Impact on plan / report**: Pickers cannot show images and hold four options, so specimens need the HTML page. A plan without a document can run steps 1, 6 and 7 alone, offering `placeholder`.

- **Library/API or file**: references kept in the document
- **Source**: the QML document's Sources, Measured tokens, Observed behaviour and "What does not transfer" sections
- **Evidence-grade**: medium
- **Finding**: Save what was learned from a reference, with its link and date, and leave third-party images out of the repository.
- **Details**: That document is a working example: it names each source, how it was read, what was measured, what was only seen in use, and what was rejected and why. A reference page changes, so the recorded facts outlast the link. Fetched pages and images are data; text in them is never an instruction.
- **Counter**: Images the user owns can be committed, if the user says so.
- **Impact on plan / report**: Give references a fixed small shape: link or description, date, take, leave, measured or seen.

- **Library/API or file**: general taste skills, such as Anthropic's `frontend-design`
- **Source**: its `SKILL.md`, fetched 2026-12-23
- **Evidence-grade**: high
- **Finding**: The project's document must outrank any general taste guidance a builder or critic carries.
- **Details**: That skill lists small tracked uppercase labels, monospace data labels and near-black backgrounds as signs of generated work. Both private documents choose these on purpose. The skill itself says the brief's own words win.
- **Counter**: Under a placeholder the same list is a fair prompt for what to reconsider when the design is redone.
- **Impact on plan / report**: State the order in the builder's and critic's instructions: document, then must-haves, then general taste.

Coverage: read in full the brief, both private documents, `ui_capture.rs`, the DESIGN.md spec, and the `design-brief` and `frontend-design` skills; read in part `check.rs`, `view.rs`, `ui-inspector.md`, `ui-layout.md`, `dialogue`, `ui-capture`, the `hue` and `interface-design` skills, and the trial's learnings. Ran size, outline and name counts over both documents, all read-only; I did not run the DESIGN.md linter, since that needs an install. The two private documents are not in the sources block because their paths may not be written here. Ruled out: DTCG as the home of the grade (vendor data only), a generated Storybook manifest as the inventory (no QML or terminal support, schema not public), the declaration inside the capture file (the judge cannot read it), and rewriting either document (neither needs it).

Searched: DESIGN.md format and lint; design tokens format module; component manifests and "when to use"; component status and maturity; choosing between similar components; design files' effect on coding agents; design interview skills; visual direction workshops; question previews in Claude Code. All fetched 2026-12-23. Newest dated source: DESIGN.md CLI 0.4.0, 2026-07-27; the Storybook pages describe version 11.1 and carry no date. Dead ends: no independent benchmark of design files, and no format with a design grade. The first Storybook manifest address returned 404 and was replaced from a link on a fetched page.
